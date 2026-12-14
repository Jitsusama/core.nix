//! A carry's hands as the `mycelium carry` command has them: this
//! machine's node over its socket, the quest's handover in its scratch,
//! `pi-carry` for what no session carries, and the quest's share.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::cell::{self, Brought};
use super::{Done, Hands, Lent, PI_CARRY, Refused, Told, Uncrossed, Untaken, ground, secrets};
use crate::client::Client;
use crate::guarded::Guarded;
use crate::placement::Placement;
use crate::record::Session;
use crate::share::exchange::Places;
use crate::share::tree::content;
use crate::wire::{Reply, Request, Response, Start, Started, Taking};

/// How long between looks at what a carry waits for.
const LOOK_EVERY: Duration = Duration::from_secs(2);

/// How long the node may take to list its ties.
const TIES_WITHIN: Duration = Duration::from_secs(30);

/// How long a carry waits, all told, for the sessions to carry and then
/// to end: time for a busy one to finish its turn and push. It then
/// waits `ANSWERED_WITHIN` of its own for each to run there.
pub const PATIENCE: Duration = Duration::from_secs(15 * 60);

/// How long a carry waits, once the sessions here have ended, for each
/// started there to run: its own, whatever the waits before it spent,
/// since a turn that ended late leaves its start no less to do. Time
/// for each arrival to fetch its trees over a slow link and for pi to
/// take its session up, while one whose arrival failed is said within
/// minutes rather than after another quarter of an hour.
const ANSWERED_WITHIN: Duration = Duration::from_secs(5 * 60);

/// The longest a carry waits in all for its starts to run there, from
/// when it first waits for them, however its quest moves meanwhile: a
/// quest whose files keep changing here keeps crossing, and would hold
/// the wait open for as long.
const ANSWERED_AT_MOST: Duration = Duration::from_secs(4 * 60 * 60);

/// How long a carry waits, once its quest is shared, for the machine
/// it goes to to say it holds each done file, where that machine's
/// link serves what it was shared at once: the share step's own
/// ([`Hands::hold_wait`]), begun again while the quest is seen to
/// cross. It counts toward neither [`PATIENCE`] nor the wait for the
/// starts to run, but for what each look itself takes. Ten minutes,
/// as long as an arrival waits for its done file by G2E0EI's reading
/// of the harness: a start asked the moment the quest was shared
/// found its done file if it came within those, so no carry that
/// went through so fails here for a done file slow to cross. A
/// command's own carry sees files land whole only, so one behind a
/// file longer in crossing than this fails with nothing started.
const HELD_WITHIN: Duration = Duration::from_secs(10 * 60);

/// The longest a carry waits in all for its done files to be held,
/// from when it first waits for them, however its quest moves
/// meanwhile: half an hour. A machine asked to carry a quest back
/// has its starts let in for an hour from the ask, by the link's
/// `CARRIES_BACK_WITHIN`, and the sessions have [`PATIENCE`] to
/// carry before this wait, so the two together stay inside that
/// hour; four hours here, as [`ANSWERED_AT_MOST`] gives the wait for
/// the starts, asked them past it, each session ended and none let
/// in. It keeps a carry's longest inside the six hours the mark of
/// a handover taken home stands too.
const HELD_AT_MOST: Duration = Duration::from_secs(30 * 60);

/// How a carry's hands put a request to the node from within it, rather
/// than over its socket: answered as the asker the node vouched for.
pub type Asking = Box<dyn Fn(&Request) -> Reply + Send>;

/// The command's hands: the node at `socket`, and the quest's share.
pub struct Through {
    socket: PathBuf,
    /// Where the node asks from within itself, what answers its
    /// requests in place of the socket, which still serves its records.
    asking: Option<Asking>,
    /// Where it is set, that whoever carries through these hands has
    /// stopped, so they wait no longer.
    stopped: Option<Arc<AtomicBool>>,
    shares: Places,
    quest: String,
    /// Where this machine's carries are put: the quest's scratch's
    /// `handover/<this machine's short hostname>/`, as the harness puts
    /// them.
    handover: PathBuf,
    until: Instant,
    /// When no wait begun afresh ends later than: [`ANSWERED_AT_MOST`]
    /// from the first, and none until then.
    afresh_by: Option<Instant>,
    /// When the share step's own wait ends ([`Hands::hold_wait`]),
    /// and when none of it begun afresh ends later than
    /// ([`HELD_AT_MOST`] from the first): none until it first waits.
    held: Option<(Instant, Instant)>,
    /// The machine these hands last shared the quest with, where it
    /// is asked each start before it holds a done file
    /// ([`started_first`]), as that share read the two machines.
    first: Option<String>,
    /// What this one carry goes by among this machine's carries
    /// ([`carrys_name`]), which a gift it makes is noted under.
    carry: String,
    /// The networks its node guards: handed to it where a node or a
    /// link's end makes these hands ([`Self::guarding`]), else asked
    /// of the node once and kept ([`Self::guarded`]).
    guarded: OnceLock<Guarded>,
    /// What the last [`Hands::share`] gave the machine it shared
    /// with of the quest to write.
    gave: Gave,
    /// Whether these hands say of the tell and the takes they put to
    /// the node that a link proved them ([`Self::proven`]).
    proven: bool,
    /// When the carry began, before any session was told: a refusal
    /// saying a time before this is an earlier carry's.
    began: jiff::Timestamp,
    /// The hash of each done file as [`Hands::done`] last read it, by
    /// session: what a start's mark says the start was of, whatever
    /// stands at the done file's name once the start has answered.
    read: BTreeMap<String, String>,
    /// The names of the done files this carry said start nothing
    /// ([`Stray`]), each said once, whatever its why becomes: no more
    /// than [`STRAYS_SAID`].
    strays: BTreeSet<String>,
    /// The sessions whose done files [`Hands::done`] last found but
    /// nothing starts from, each with why.
    unread: Vec<(String, String)>,
    /// The sessions whose refusals [`Hands::refused`] last found but
    /// couldn't read, each with why.
    refusals_unread: Vec<(String, String)>,
    /// The done files this carry holds for itself alone, each by its
    /// session with the hold on it ([`held`]), let go as these hands
    /// are dropped.
    holding: BTreeMap<String, fs::File>,
}

/// What a carry's share gave the machine it went to of the quest to
/// write, which says what the carry owes that gift after: nothing
/// asks this machine's gifts of a carry that gave none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Gave {
    /// Nothing: the machine is one of the person's own, or a room
    /// the quest is only shared with.
    Nothing,
    /// To write, where the machine was given the quest already, by
    /// a person or by another carry: none of this carry's to take
    /// back.
    Stood,
    /// To write, where the machine was given nothing of it: this
    /// carry's own, to take back should its share fail.
    Own,
}

/// A name no other carry on this machine goes by, for what one
/// makes to be told from another's: this process, the moment, and
/// how many it has named.
fn carrys_name() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NAMED: AtomicU64 = AtomicU64::new(0);
    format!(
        "{}-{}-{}",
        std::process::id(),
        jiff::Timestamp::now().as_nanosecond(),
        NAMED.fetch_add(1, Ordering::Relaxed)
    )
}

impl Through {
    /// Hands for carrying `quest` through the node at `socket`, with the
    /// quest's share in `shares`, waiting no longer than `patience` for
    /// the sessions to carry and then to end, and `ANSWERED_WITHIN` more
    /// for each to run there.
    #[must_use]
    pub fn new(socket: PathBuf, shares: Places, quest: &str, patience: Duration) -> Self {
        // The hostname, not the name the machine goes by in the realm:
        // the harness writes and reads `handover/<hostname>/`, so a
        // machine whose `--machine` differs would lose its carry's notes
        // here until both read the node's record instead.
        let host = rustix::system::uname()
            .nodename()
            .to_string_lossy()
            .into_owned();
        let handover = handover(&shares.scratch, quest, &host);
        Self {
            socket,
            asking: None,
            stopped: None,
            shares,
            quest: quest.to_owned(),
            handover,
            until: Instant::now() + patience,
            afresh_by: None,
            held: None,
            first: None,
            carry: carrys_name(),
            guarded: OnceLock::new(),
            gave: Gave::Nothing,
            proven: false,
            began: jiff::Timestamp::now(),
            read: BTreeMap::new(),
            strays: BTreeSet::new(),
            unread: Vec::new(),
            refusals_unread: Vec::new(),
            holding: BTreeMap::new(),
        }
    }

    /// These hands, putting each request to `asking` rather than the
    /// socket: the node's own, carrying on a carry it vouched for.
    #[must_use]
    pub fn asking(mut self, asking: Asking) -> Self {
        self.asking = Some(asking);
        self
    }

    /// These hands, judging by `guarded` and asking no node for it: the
    /// word of the node, or of the link's end, whose process makes
    /// them.
    #[must_use]
    pub fn guarding(mut self, guarded: Guarded) -> Self {
        self.guarded = OnceLock::from(guarded);
        self
    }

    /// These hands, for a carry that began at `began`, before they were
    /// made: its session was told first, so a refusal it wrote since then
    /// is this carry's.
    #[must_use]
    pub fn since(mut self, began: jiff::Timestamp) -> Self {
        self.began = began;
        self
    }

    /// These hands, waiting no longer once `stopped` is set, as a node's
    /// are once it stops.
    #[must_use]
    pub fn stopping(mut self, stopped: Arc<AtomicBool>) -> Self {
        self.stopped = Some(stopped);
        self
    }

    /// These hands, saying of the tell and the takes they put to the
    /// node that a link proved them, as the two requests have it
    /// ([`Request::Steer`]'s `proven`): a link's end alone makes them
    /// so, of a carry the machine that made this one asked for the
    /// person ([`for_a_link`]). The starts a carry asks after say
    /// nothing of it.
    #[must_use]
    pub fn proven(mut self) -> Self {
        self.proven = true;
        self
    }

    /// The networks the node guards, by which each machine of a carry
    /// is judged: what these hands were handed ([`Self::guarding`]),
    /// else what the node answers at their first judging, or that it
    /// answered none, kept for these hands' life.
    fn guarded(&self) -> &Guarded {
        self.guarded
            .get_or_init(|| Guarded::asked(|request| self.ask(request).ok()))
    }

    /// The node's answer to `request`, or why there is none.
    fn ask(&self, request: &Request) -> Result<Response, String> {
        if let Some(asking) = &self.asking {
            return asking(request);
        }
        Client::connect(&self.socket)
            .and_then(|mut client| client.ask(request))
            .map_err(|error| format!("the node didn't answer: {error}"))?
    }

    /// Machine `to` as the node, carrying, knows it, or none where it
    /// knows of none so named.
    fn linked(&self, to: &str) -> Result<Option<crate::facts::Machine>, String> {
        self.here_and(to).map(|(_, linked)| linked)
    }

    /// This machine, which the node answers first of its machines, and
    /// machine `to` as [`Through::linked`] gives it.
    fn here_and(
        &self,
        to: &str,
    ) -> Result<(Option<crate::facts::Machine>, Option<crate::facts::Machine>), String> {
        match self.ask(&Request::Machines)? {
            Response::Machines(machines) => {
                let mut machines = machines.into_iter();
                let here = machines.next();
                Ok((here, machines.find(|one| one.name == to)))
            }
            other => Err(format!("the node answered {other:?} for its machines")),
        }
    }

    /// Machine `to` as [`Through::linked`] knows it, refused where it is
    /// out of reach and no link has spoken of it since the node began:
    /// whether it is a worker is its link's word, which a node opened
    /// again hasn't heard until it is in reach again, as an eased carry's
    /// ground holds ([`ground::firm`]). One whose link dropped after it
    /// spoke this run is known as it was, so the carry goes on, and its
    /// start waits for the node to dial it again. A node too old to say
    /// what it heard refuses every machine out of reach, as before.
    fn reached(&self, to: &str) -> Result<Option<crate::facts::Machine>, String> {
        let linked = self.linked(to)?;
        if out_of_reach(linked.as_ref()) {
            return Err(format!(
                "{to} is out of reach, so nothing is carried there now"
            ));
        }
        Ok(linked)
    }
}

/// Whether `far` is a worker beside `here`, this machine, to this
/// machine's end of their link: each declares itself a worker, and
/// this machine's own record names no `far` as having made it. The
/// link between such two says of a quest only its handover, and
/// only of one given ([`crate::share::exchange`]), whichever way
/// that link was made: a room reaches the room beside it by a key's
/// link and no provider's, so it isn't marked a worker here, and
/// one paid for that names no day it leaves reads as one of the
/// person's own in the cloud. By reading the link, a machine's end
/// toward the one that made it serves every quest shared, whatever
/// both declare, and that maker's end toward it is a worker's
/// beside it where both declare so and no provider's link reaches
/// it: so only this machine's record of its own maker leaves the
/// gift out, and nothing `far` says of who made it moves it. Where
/// that record names `far` and the link in use came in by a key
/// that released nothing, the link is a worker's beside it all the
/// same, and the quest is only offered: nothing here reads how the
/// link stands.
fn workers_beside(
    here: Option<&crate::facts::Machine>,
    far: Option<&crate::facts::Machine>,
    guarded: &Guarded,
) -> bool {
    type Machine = crate::facts::Machine;
    let made = |one: &Machine, by: &Machine| one.made_by.as_deref() == Some(by.name.as_str());
    both_work(here, far, guarded) && here.zip(far).is_some_and(|(here, far)| !made(here, far))
}

/// Whether `here` and `far` are each given a worker's standing.
fn both_work(
    here: Option<&crate::facts::Machine>,
    far: Option<&crate::facts::Machine>,
    guarded: &Guarded,
) -> bool {
    let given = |said: &crate::declared::Declared| said.given_as_worker(guarded);
    let works = |one: &crate::facts::Machine| one.declared.as_ref().is_some_and(given);
    here.zip(far)
        .is_some_and(|(here, far)| works(here) && works(far))
}

/// Whether `far` is asked each start of a carry from `here`, this
/// machine, before it holds a done file: each declares itself a
/// worker and no provider's link reaches `far`, whichever made the
/// other. By reading the link, the end of such a machine that this
/// one didn't make takes a quest's handover only once it has let an
/// arrival of the carry, the worker that made this one as a room
/// beside it, so waiting for it to hold a done file first would
/// wait on what only a start brings. One this machine made by a
/// key's link takes what it is given at once, and could be waited
/// for; it is started first all the same, as it was before any
/// carry waited, since nothing here has traced that this machine's
/// end keeps what such a machine says it holds. This is no rule of
/// who is given a quest, which [`workers_beside`] is: it leaves the
/// worker that made this machine out of the gift, and that worker
/// is started first here.
fn started_first(
    here: Option<&crate::facts::Machine>,
    far: Option<&crate::facts::Machine>,
    guarded: &Guarded,
) -> bool {
    both_work(here, far, guarded) && !far.is_some_and(|one| one.worker)
}

/// Whether `linked`, as [`Through::linked`] gives it, is out of reach with
/// no link having spoken of it since its node began, so what it is can't
/// be told; one whose link dropped after it spoke this run is known as it
/// was.
fn out_of_reach(linked: Option<&crate::facts::Machine>) -> bool {
    linked.is_some_and(|one| one.state != crate::facts::Readiness::Ready && one.heard.is_unheard())
}

/// Gives machine `to` a seat on `quest`, marked as the carry's own
/// ([`Places::session_for_a_carry`]), for
/// a carry of it this node is about to ask `from`'s node to make,
/// where `to` is one this node's links serve as a worker
/// ([`ground::kept_as_lent`]) or a room it names for agents, whose
/// link is a worker's whenever it links and which reads as no worker
/// from this node's start until that link is back. The session carried there
/// writes the quest's record where it lands, and this node takes
/// nothing a worker says of a quest it never gave it; the handover
/// comes from `from`, so a seat is enough, and it is sent no scratch
/// unasked. One of the person's own is served every quest and given
/// nothing. A worker this node reads as taking no carries is seated
/// all the same, since whether it takes one is `from`'s node's to
/// judge, by its own word of it. A seat or a gift to write that
/// stands is left as it is; a gift to read becomes the seat, marked
/// as the person's own as the gift was ([`Places::give_a_session`]),
/// which the log says with how it is taken back. Nothing here shares the quest
/// with this machine's links again, so a sharing the person stopped
/// stays stopped. Answers whether it gave the seat where `to` was
/// given nothing of the quest, since only such a seat is taken back
/// where the carry lands nowhere ([`session_after`]); any other stands
/// whatever the carry comes to, and so does the carry's own once a
/// person gives `to` the quest by any word, which rewrites its mark
/// ([`Places::given_a_session_for_a_carry`]). The carry is marked as asked
/// of `from` before its own seat is ([`Places::asking_a_carry`]),
/// which the last ask of it answered takes away ([`settled`]), so
/// a node stopped as it waits can say at its next start what it
/// left ([`asked_as_stopped`]). The seat is marked holding this
/// machine's gifts, as a person's word that gives the quest holds
/// them.
/// No seat is given on a quest no worker's link is served, or one
/// whose handover here can't be told free of secrets ([`seatable`]):
/// the carry is asked all the same, and the log says why and that
/// what is written where it lands stays there. The quest's ledger is
/// held from that judging until the seat is marked, so no end or
/// stop of the quest comes between the two, and the seat is looked
/// for once more under that hold: an ask of the same carry begun
/// beside this one may have given it meanwhile, and its seat, read
/// as a gift, would be made a person's that nothing takes back. On a quest a
/// worker began, `to`, given nothing of it, is first marked as
/// beginning it too ([`Places::begun_beside`]), so the seat reads as
/// no person's gift: what `to` writes of the record comes home, and
/// no gate it asks of the quest is answered, the quest being here by
/// a worker's word alone. The carry's mark says where this ask made
/// that one ([`Places::carry_began`]), so it goes with the seat the
/// carry takes back ([`session_after`]), and with a seat that couldn't
/// be marked; one that stood before the ask is never its to take. Where the marks can't be looked at,
/// nothing says by whose word the quest is here, so `to` is given
/// no seat and no mark on a guess, and the log says so; the carry is
/// asked all the same. One the person gave the quest to read keeps
/// what that gift answers it, whatever the marks say.
///
/// # Errors
///
/// When the seat, or the mark before it, can't be made, so nothing
/// is asked of `from`.
pub fn session_for_asked(
    shares: &Places,
    (quest, from): (&str, &str),
    to: &crate::facts::Machine,
    guarded: &Guarded,
) -> Result<bool, String> {
    let a_machine = to.held_for == crate::facts::HeldFor::Agents;
    if !(ground::kept_as_lent(to, guarded) || a_machine) {
        return Ok(false);
    }
    let to = &to.name[..];
    if shares.given_a_session(to, quest) || shares.given_to_write(to, quest) {
        return Ok(false);
    }
    let held = match seatable(shares, quest) {
        Ok(held) => held,
        Err(why) => {
            said!(
                "mycelium: {to} is given no seat on {quest} for the carry there asked \
                 of {}, since {why}; what a session carried there writes of it stays \
                 there",
                crate::declared::controls_escaped(from)
            );
            return Ok(false);
        }
    };
    // Looked for again under the hold: an ask beside this one gives
    // the carry's seat holding it too.
    if shares.given_a_session(to, quest) || shares.given_to_write(to, quest) {
        return Ok(false);
    }
    let (read, whole) = (shares.given(to, quest), shares.given_attachments(to, quest));
    let begun = match shares.begun_read(quest) {
        Ok(false) => false,
        _ if read => false,
        Ok(true) => true,
        Err(error) => {
            said!(
                "mycelium: {to} is given no seat on {quest} for the carry there asked \
                 of {}, since whether a worker began it couldn't be looked at: {error}; \
                 what a session carried there writes of it stays there",
                crate::declared::controls_escaped(from)
            );
            return Ok(false);
        }
    };
    // A gift to read is the person's, so the seat it becomes is too,
    // and no worker began a quest so given; one given where nothing
    // stood is the carry's, and marked so.
    let seated = if read {
        shares.give_a_session(to, quest)
    } else {
        let makes = begun && !shares.began(to, quest);
        session_marked(shares, (quest, from), to, makes)
    };
    drop(held);
    seated.map_err(|error| {
        format!(
            "{quest} couldn't be given to {to} as a seat, so what a session carried \
             there wrote of it wouldn't come back here, and nothing is asked of {from}; \
             carry again once it can be: {error}"
        )
    })?;
    let less = if whole {
        ", and is sent its attachments whole no more"
    } else {
        ""
    };
    let ungated = if begun {
        ", as one that began it too, a worker having begun it, so no gate it asks of it \
         is answered"
    } else {
        ""
    };
    said!(
        "mycelium: {to} is given a seat on {quest}{ungated}, for the carry there asked of \
         {}{less}; it stays so{}, until the quest ends or \
         `mycelium unshare {quest} --from {to}`",
        crate::declared::controls_escaped(from),
        if read {
            " whatever comes of the carry"
        } else {
            " unless the carry lands nowhere"
        }
    );
    Ok(!read)
}

/// Gives `to`, given nothing of `quest`, the carry's own seat on it
/// ([`Places::session_for_a_carry`]), the carry being marked as asked
/// of `from` first ([`Places::asking_a_carry`]): a node stopped
/// before `from`'s answers then starts on that mark
/// ([`asked_as_stopped`]). Where `makes` says no mark of `to` as
/// beginning the quest stands and a worker began it, the carry's
/// mark says this ask makes that one, which is then made
/// ([`Places::begun_beside`]), before the seat. A seat that can't
/// be marked leaves neither: no seat stands for them to speak of.
/// A node stopped between that mark and the seat leaves it, and no
/// start takes it away.
fn session_marked(
    shares: &Places,
    (quest, from): (&str, &str),
    to: &str,
    makes: bool,
) -> io::Result<()> {
    shares.asking_a_carry(to, quest, from, makes)?;
    let begun = if makes {
        shares.begun_beside(to, quest)
    } else {
        Ok(())
    };
    let seated = begun.and_then(|()| shares.session_for_a_carry(to, quest));
    if seated.is_err() {
        if makes {
            let _ = shares.began_no_more(to, quest);
        }
        let _ = shares.asked_no_more(to, quest);
    }
    seated
}

/// Settles what the asks of a carry of `quest` to `to`, the last of
/// them answered by `from`'s node, owe the seat one of them gave
/// (`owed`): where that one was refused or never answered, the seat
/// is taken back or left and the answer says which for the person
/// ([`session_after`]); where it answered as done the seat stands and
/// nothing is said. The carry's mark as asked
/// ([`Places::asking_a_carry`]) then goes, unless another ask of it
/// is still out, since the person has their answer: after the seat
/// is settled, so a node stopped between the two starts on a mark
/// with no seat and says nothing, never on a seat with no mark.
#[must_use]
pub fn settled(
    shares: &Places,
    (quest, from): (&str, &str),
    to: &str,
    (owed, refused): (Owed, bool),
) -> Option<String> {
    let said = refused.then(|| session_after(shares, (quest, from), to, owed));
    if owed != Owed::Beside
        && let Err(error) = shares.asked_no_more(to, quest)
    {
        said!(
            "mycelium: the mark of the carry of {quest} to {to} this node asked couldn't \
             be taken away, so a node started on it speaks of that seat again: {error}"
        );
    }
    said
}

/// Says, as a node starts, what became of each carry it has no
/// answer to ([`Places::carries_asking`]): the asks of a carry keep
/// what they found in the node alone, so one stopped before the last
/// of them was answered settled nothing ([`settled`]), and neither
/// did one whose ask that gave the seat was dropped with no answer,
/// whatever asks of that carry came after. A seat that
/// still reads as the carry's own ([`Places::given_a_session_for_a_carry`]) is
/// left, since a session may have started there, and the log says so
/// once, with how it is taken back by hand; one a person gave anew
/// since, or that stands no more, is theirs or gone, and nothing is
/// said of it. Where the carry's mark says its ask marked the
/// machine as beginning the quest too ([`Places::carry_began`]) and
/// that mark stands, it is left as well, since nothing here tells a
/// seat a session used from one none did, and the log says so once:
/// the carry's mark was the one record of whose it was, and taking
/// the seat back by hand leaves it. The carry's mark goes either
/// way. Nothing holds the seat's
/// mark between that look and the line, so a gift made in that
/// moment is spoken of as the carry's.
pub fn asked_as_stopped(shares: &Places) {
    let asking = match shares.carries_asking() {
        Ok(asking) => asking,
        Err(error) => {
            said!(
                "mycelium: the carries this node was asking as it stopped can't be \
                 read, so a seat one of them gave is left unsaid: {error}"
            );
            return;
        }
    };
    for (to, quest, from) in asking {
        let stands = shares.given_a_session_for_a_carry(&to, &quest);
        let from = if from.is_empty() {
            "another machine"
        } else {
            &from
        };
        let from = crate::declared::controls_escaped(from);
        if stands {
            said!(
                "mycelium: {to} keeps the seat on {quest} given for a carry asked of \
                 {from}, which this node has no answer to, since a session may have \
                 started there; if none did, take it back with `mycelium unshare \
                 {quest} --from {to}`"
            );
        }
        if shares.carry_began(&to, &quest) && shares.began(&to, &quest) {
            said!(
                "mycelium: {to} stays marked as one that began {quest} too, by a carry \
                 asked of {from} which this node has no answer to: no gate it asks of \
                 the quest is answered, and taking its seat back by hand leaves that \
                 mark"
            );
        }
        // Said first, so a node stopped between the two says it again
        // rather than never.
        if let Err(error) = shares.asked_no_more(&to, &quest)
            && stands
        {
            said!(
                "mycelium: the mark of the carry of {quest} to {to} this node asked \
                 couldn't be taken away, so that seat is spoken of at each start: {error}"
            );
        }
    }
}

/// Marks `quest`'s handover as taken from `from` on this machine,
/// before this machine's node asks `from`, for the person, to carry
/// the quest back here ([`Places::take_home_for_a_carry`]): the end
/// that made a worker asks it for nothing of a quest's scratch but
/// a gate's, a lend's and an outbox's files, so unmarked, what the
/// worker's sessions hand over stayed there, and each ended there
/// and started nowhere. The mark is made whatever `from` is to this
/// node. `there` is `from` as this node's record holds it, read as
/// a seat's machine is ([`session_for_asked`]): what a machine served
/// as no worker hands over crosses as the rest of its quest does,
/// by no mark, so one that can't be made for it is only said in
/// the log. Where the quest's handover here isn't yet named for
/// sharing ([`Places::names_handover_anew`]), it is looked through
/// for a file that names a secret ([`secrets::first_in`]), as a
/// carry made from here and a seat given look through it, and
/// named on that one reading, before the mark: named, any file of
/// it may be served to a worker given the quest to write.
///
/// # Errors
///
/// When that look finds such a file or can't be made, whatever
/// `from` is: nothing is named or marked, and nothing asked. What
/// the refusal gives the person: no file named as a secret is sent
/// to a worker, and no session is told to carry. Or when the mark
/// can't be made, or the handover named, for a machine this
/// node's record holds as a worker, so nothing is asked of it.
/// What that refusal gives the person: no session is told to
/// carry, where each could have ended there with nothing to start
/// it here.
pub fn takes_home(
    shares: &Places,
    (quest, from): (&str, &str),
    there: Option<&crate::facts::Machine>,
    guarded: &Guarded,
) -> Result<(), String> {
    let runs_on = "None was told to carry, and each runs on where it is";
    let anew = shares.names_handover_anew(quest);
    if anew {
        let handover = shares.scratch.join(quest).join("handover");
        let asked = crate::declared::controls_escaped(from);
        match secrets::first_in(&handover) {
            Ok(None) => {}
            Ok(Some(secret)) => {
                return Err(format!(
                    "{quest} isn't asked back from {asked}: {} names a secret, and taking \
                     what {asked} hands over shares the quest's handover here, of which a \
                     worker given the quest to write may then be sent any file. {runs_on}; \
                     take the secret out and ask again",
                    secret.display()
                ));
            }
            Err(error) => {
                return Err(format!(
                    "{quest} isn't asked back from {asked}: its handover here can't be \
                     told free of secrets ({error}), and taking what {asked} hands over \
                     shares the whole of it. {runs_on}"
                ));
            }
        }
    }
    let named = if anew {
        shares.name_handover(quest)
    } else {
        Ok(())
    };
    let Err(error) = named.and_then(|()| shares.take_home_for_a_carry(from, quest)) else {
        return Ok(());
    };
    let worker = held_as_worker(there, guarded);
    let from = crate::declared::controls_escaped(from);
    if worker {
        return Err(format!(
            "{quest} isn't asked back from {from}, which this machine's record holds as a \
             worker: its handover couldn't be marked as taken from {from} for the carry \
             ({error}), and unmarked, what a worker's sessions hand over isn't taken \
             here, so each could end on {from} and start nowhere. {runs_on}"
        ));
    }
    said!(
        "mycelium: {quest}'s handover isn't marked as taken from {from} for the carry back \
         asked of it: {error}; where {from} is served as no worker here, it crosses as the \
         rest of the quest does"
    );
    Ok(())
}

/// Takes away the mark of `quest`'s handover as taken from `from`
/// ([`takes_home`]) once the carry back asked of `from` is answered
/// as carried ([`Places::take_home_no_more`]). One that can't be taken away
/// stands, which the log says: `from` then goes on handing over
/// under its own folder of that handover until the quest is taken
/// back from it or a later carry back from it is answered.
pub fn takes_home_no_more(shares: &Places, quest: &str, from: &str) {
    if let Err(error) = shares.take_home_no_more(from, quest) {
        said!(
            "mycelium: the mark of {quest}'s handover as taken from {} for a carry back \
             couldn't be taken away, so it stands: {error}",
            crate::declared::controls_escaped(from)
        );
    }
}

/// Keeps what the carry back about to be asked of `from` listed of
/// `quest` beside the mark of its handover ([`takes_home`]), for the
/// end of a link made again after the ask to let its arrivals by
/// ([`Places::keep_asked_back`]), and answers what ends it
/// ([`asked_back_over`]). Kept just before the ask is handed to the
/// link's end, so none is kept for a carry refused before.
///
/// # Errors
///
/// When it can't be kept for a machine this node's record holds as
/// a worker, so nothing is asked of it: each arrival is let only
/// once its name is kept with the listing
/// ([`Places::let_asked_back_under`]), and where the listing can't
/// be read that fails too. What the refusal gives the person: no
/// session is told to carry where its arrival here would be
/// refused. For any other machine it is only said in the log, and
/// the carry is asked: where this machine's end holds that machine
/// as a worker all the same, as one the record let go of may be,
/// an arrival is let by the ask in hand alone, and refused where
/// its name can't be kept with the listing.
pub fn keeps_asked_back(
    shares: &Places,
    (quest, from): (&str, &str),
    listed: &BTreeSet<String>,
    there: Option<&crate::facts::Machine>,
    guarded: &Guarded,
) -> Result<Option<u64>, String> {
    let error = match shares.keep_asked_back(from, quest, listed) {
        Ok(kept) => return Ok(Some(kept)),
        Err(error) => error,
    };
    let worker = held_as_worker(there, guarded);
    let from = crate::declared::controls_escaped(from);
    if worker {
        return Err(format!(
            "{quest} isn't asked back from {from}, which this machine's record holds as a \
             worker: what the ask lists couldn't be kept beside the mark of its handover \
             ({error}), and an arrival whose name can't be kept with it is refused, so \
             each could end on {from} and start nowhere. None was told to carry, and each \
             runs on where it is"
        ));
    }
    said!(
        "mycelium: what the carry back asked of {from} lists of {quest} isn't kept beside \
         its mark: {error}"
    );
    Ok(None)
}

/// Whether this node's record holds `there` as a worker: one kept
/// as lent, or held for agents. A machine the record doesn't hold
/// counts as none.
fn held_as_worker(there: Option<&crate::facts::Machine>, guarded: &Guarded) -> bool {
    there.is_some_and(|one| {
        ground::kept_as_lent(one, guarded) || one.held_for == crate::facts::HeldFor::Agents
    })
}

/// Ends what [`keeps_asked_back`] kept as `kept` of the carry back
/// asked of `from`, now that ask is over: taken away where its
/// answer reached this node ([`Places::asked_back_answered`]), and
/// where its link `dropped` it unanswered, marked so and left for
/// the rest of its hour ([`Places::asked_back_dropped`]), since the
/// carry may run on there. What can't be changed stands as it was
/// kept for the hour from its ask, which the log says. Answers
/// whether what the ask listed stands for a link made again: its
/// link dropped it, and it is kept under a standing mark, can be
/// read and is of this hour ([`Places::asked_back_stands`]).
#[must_use]
pub fn asked_back_over(
    shares: &Places,
    (quest, from): (&str, &str),
    kept: u64,
    dropped: bool,
) -> bool {
    let over = if dropped {
        shares.asked_back_dropped(from, quest, kept)
    } else {
        shares.asked_back_answered(from, quest, kept)
    };
    if let Err(error) = over {
        said!(
            "mycelium: what the carry back asked of {} listed of {quest} stands as it was \
             kept, for the hour from its ask: {error}",
            crate::declared::controls_escaped(from)
        );
    }
    dropped && shares.asked_back_stands(from, quest, kept)
}

/// How the refusal of a carry of `quest` to `to` opens where its step
/// `step` failed, as [`for_the_person`] answers it.
fn failed_at(quest: &str, to: &str, step: &str) -> String {
    format!("{quest} wasn't carried to {to}: its {step} failed: ")
}

/// Whether `why`, another machine's node's refusal of a carry of
/// `quest` to `to`, says a step failed before any session was started
/// on `to` ([`for_the_person`]): finding its sessions, carrying their
/// work into the handover, or sharing it. It is read whole from its
/// start, so words a refusal only quotes never match, and one worded
/// any other way is read as one that may have landed a session.
#[must_use]
pub fn landed_nowhere(why: &str, quest: &str, to: &str) -> bool {
    use super::Step;
    [Step::Find, Step::Push, Step::Share]
        .iter()
        .any(|step| why.starts_with(&failed_at(quest, to, step.name())))
}

/// What an ask of a carry that was refused or never answered owes the
/// seat given for the carry, as the asks of that carry out at once
/// found between them ([`session_after`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owed {
    /// Another ask of the same carry is still out, and settles the
    /// seat once it is answered.
    Beside,
    /// One of them may have landed a session on the machine, or the
    /// quest's sessions run there already.
    Landed,
    /// None of them can have landed a session there.
    Nowhere,
}

/// What becomes of the seat on `quest` that [`session_for_asked`] gave
/// `to`, given nothing of it before, once a carry asked of `from`'s
/// node was refused or never answered, as `owed` says: taken back
/// ([`Places::take_back_a_carrys`]) where no ask of the carry landed
/// a session there, so a room keeps no seat on a quest no session of
/// which went to it, and with it the mark of `to` as beginning the
/// quest too where this carry made it ([`Places::carry_began`]);
/// left where one may have, since taking it back would leave
/// what that session writes of the quest's record there; and left to
/// another ask of the carry that is still out. The mark is read again
/// first, minutes after it was made, whatever is owed: only one that
/// still reads as the carry's own ([`Places::given_a_session_for_a_carry`]) is
/// this carry's to speak of. One a person gave anew since, by hand,
/// to write, to read or by sharing the quest with `to` again, is
/// theirs and is left, and the answer says only that, naming no way
/// to take back what they gave. The seat is looked at once more and
/// taken holding this machine's gifts, as each word of a person's
/// that gives the quest holds them, so a gift made in that moment
/// stands before the look and is left, or waits until the seat is
/// gone; where they can't be held the seat is left, and the answer
/// says how it is taken back by hand. Says
/// which in the log, and answers it for the person, with how the
/// seat is taken back by hand where the carry's own stands.
#[must_use]
pub fn session_after(shares: &Places, (quest, from): (&str, &str), to: &str, owed: Owed) -> String {
    let by_hand = format!("`mycelium unshare {quest} --from {to}`");
    let seat = format!("{to}'s seat on {quest}, given for this carry,");
    let theirs = || {
        if shares.given(to, quest) {
            format!("{seat} was given anew since, so it is left")
        } else {
            format!("{seat} stands no more, so there is none to take away")
        }
    };
    let said = match owed {
        _ if !shares.given_a_session_for_a_carry(to, quest) => theirs(),
        Owed::Beside => format!(
            "{seat} is left while another carry of it there is asked, which settles it \
             once it is answered"
        ),
        Owed::Landed => format!(
            "{to} keeps the seat on {quest} given for this carry, since a session may \
             have started there; if none did, take it back with {by_hand}"
        ),
        Owed::Nowhere => match shares.take_back_a_carrys(to, quest) {
            Ok(true) => {
                let taken = format!("{seat} is taken back, since no session started there");
                let began = shares.carry_began(to, quest);
                match began.then(|| shares.began_no_more(to, quest)) {
                    Some(Err(error)) => format!(
                        "{taken}, though the mark this carry made of {to} as beginning \
                         it too couldn't be: {error}"
                    ),
                    _ => taken,
                }
            }
            Ok(false) => theirs(),
            Err(error) => format!(
                "{seat} couldn't be taken back though no session started there, so take \
                 it back with {by_hand}: {error}"
            ),
        },
    };
    said!(
        "mycelium: the carry asked of {} didn't answer as done: {said}",
        crate::declared::controls_escaped(from)
    );
    said
}

/// `quest`'s ledger, held, where a worker may be given a seat on it
/// for a carry this node asks, or why none is. A quest this machine
/// doesn't share, one that ended and stopped among them, is served
/// to no link, so a seat on it would bring nothing home, and no end
/// of it would take the seat back ([`Places::take_back_from_all`]
/// runs as a shared quest's end stops it). A ledger's file alone
/// doesn't say a worker's link is served the quest: one a person
/// stopped sharing here is served to none, whatever ledger of it is
/// left, and one shared only for the quests under it is withheld
/// from every worker. A machine seated on the quest may ask by name
/// any file of a scratch folder the quest's ledger shares, this
/// machine's handover of it among them. Only that handover is looked
/// through for a file that names a secret ([`secrets::first_in`]),
/// once, as the seat is given, as a carry made from here looks
/// through it and gives no worker such a handover: none is seated
/// while one is found, nor while that can't be told. That look is
/// made once, of the handover alone; what is written there after,
/// and each other folder it may ask, is judged by name as it is
/// asked and as it is sent
/// ([`crate::share::exchange::Exchange::stays_home`]). The ledger is held while all that is read, and handed
/// back held, so it stands until the seat is marked; no lock is
/// made for a quest that has no ledger.
fn seatable(shares: &Places, quest: &str) -> Result<crate::share::ledger::Held, String> {
    let unshared = || "this machine doesn't share it".to_owned();
    let ledgers = shares.ledgers();
    if !crate::share::ledger::is_quest(quest) || !ledgers.shares(quest) {
        return Err(unshared());
    }
    let held = match ledgers.hold_shared(quest) {
        Ok(Some(held)) => held,
        Ok(None) => return Err(unshared()),
        Err(error) => return Err(format!("its ledger can't be held: {error}")),
    };
    if ledgers.unshared(quest) {
        return Err("a person stopped sharing it here".to_owned());
    }
    if held.ledger.above {
        return Err("it is shared here only for the quests under it".to_owned());
    }
    let handover = shares.scratch.join(quest).join("handover");
    match secrets::first_in(&handover) {
        Ok(None) => Ok(held),
        Ok(Some(secret)) => Err(format!(
            "{} in its handover here names a secret, which a machine seated on it \
             could ask for by name",
            secret.display()
        )),
        Err(error) => Err(format!(
            "its handover here can't be told free of secrets: {error}"
        )),
    }
}

impl Through {
    /// Each of `done` with the hash of its done file in the handover
    /// here, read as a carry reads one to start from ([`plain`],
    /// [`Plain::whole`]), so nothing left at a done file's name
    /// holds a look or floods it; none for one that can't be read
    /// so.
    fn done_read<'a>(&self, done: &'a [Done]) -> Vec<(&'a str, Option<String>)> {
        let hash = |one: &Done| {
            let path = self.handover.join(format!("{}{DONE}", one.session));
            let read = plain(&path).ok()?.whole().ok()?;
            Some(content(&read).hash)
        };
        done.iter()
            .map(|one| (one.session.as_str(), hash(one)))
            .collect()
    }
}

impl Hands for Through {
    fn machines(&mut self) -> Result<Vec<String>, String> {
        match self.ask(&Request::Machines)? {
            // This one first, then each other one.
            Response::Machines(machines) => {
                Ok(machines.into_iter().skip(1).map(|one| one.name).collect())
            }
            other => Err(format!("the node answered {other:?} for its machines")),
        }
    }

    fn lent(&mut self, to: &str) -> Result<Lent, String> {
        Ok(self
            .reached(to)?
            .map_or(Lent::Not, |one| Lent::of(&one, self.guarded())))
    }

    fn sessions(&mut self) -> Result<Vec<Session>, String> {
        match self.ask(&Request::Sessions)? {
            Response::Sessions(sessions) => Ok(sessions),
            other => Err(format!("the node answered {other:?} for its sessions")),
        }
    }

    fn boot(&self) -> Option<String> {
        fs::read_to_string("/proc/sys/kernel/random/boot_id")
            .ok()
            .map(|boot| boot.trim().to_owned())
    }

    fn steer(&mut self, address: &str, steer: Value) -> Result<Told, String> {
        let asked = Request::Steer {
            address: address.to_owned(),
            steer,
            proven: self.proven,
        };
        match self.ask(&asked)? {
            Response::Steered {
                by,
                carries_on,
                carries_with,
                ..
            } => Ok(Told {
                by,
                carries_on,
                carries_with,
            }),
            other => Err(format!("the node answered {other:?} for a steer")),
        }
    }

    fn refused(&mut self) -> Result<Vec<Refused>, String> {
        let (refused, unread) = looked(&self.handover, self.began)?;
        self.refusals_unread = unread;
        Ok(refused)
    }

    fn refusals_unread(&mut self) -> Vec<(String, String)> {
        self.refusals_unread.clone()
    }

    fn done(&mut self) -> Result<Vec<Done>, String> {
        let Handed {
            unstarted: read,
            strays,
        } = handed(&self.handover)?;
        self.unread.clear();
        // Said once a carry, which looks at its handover every while.
        for stray in strays {
            if self.strays.len() < STRAYS_SAID && self.strays.insert(stray.named.clone()) {
                said!("mycelium: {}", stray.line(&self.handover));
            }
            self.unread
                .extend(stray.filed.map(|session| (session, stray.why)));
        }
        self.read = read
            .iter()
            .map(|(one, hash)| (one.session.clone(), hash.clone()))
            .collect();
        Ok(read.into_iter().map(|(one, _)| one).collect())
    }

    fn unread(&mut self) -> Vec<(String, String)> {
        self.unread.clone()
    }

    fn left_since_told(&mut self, session: &str) -> bool {
        left(&self.handover, session, self.began)
    }

    fn forget_failed(&mut self, of: &BTreeSet<&str>) {
        match forget_failed(&self.handover, of) {
            Ok(gone) => {
                for session in gone {
                    said!(
                        "took away the word that an earlier carry of {} failed, left in {}, \
                         since this carry may start it where it goes",
                        escaped_and_cut(&session, STRAY_NAMED),
                        self.handover.display()
                    );
                }
            }
            Err(error) => said!(
                "the words an earlier carry that failed left couldn't be taken away, so one \
                 may answer a done file this carry starts from: {error}"
            ),
        }
    }

    fn failed_stands(&mut self, session: &str) -> bool {
        failed_stands(&self.handover, session)
    }

    fn hold(&mut self, sessions: &[&str]) -> Vec<String> {
        let mut elsewhere = Vec::new();
        // Asked again for across them all, never for each: a hold
        // that lingers is one program starting, not one a done file.
        let until = Instant::now() + HELD_ASKED;
        for session in sessions {
            if self.holding.contains_key(*session) {
                continue;
            }
            let shown = escaped_and_cut(session, STRAY_NAMED);
            let asked_for = until.saturating_duration_since(Instant::now());
            match held(&self.handover, session, asked_for) {
                Ok(Some(hold)) => {
                    self.holding.insert((*session).to_owned(), hold);
                }
                Ok(None) => {
                    said!(
                        "{shown}'s done file in {} is held by another carry, or by this \
                         machine's node bringing its session back, so this carry starts \
                         nothing of it",
                        self.handover.display()
                    );
                    elsewhere.push((*session).to_owned());
                }
                // Carried unheld, as every carry was before: a handover
                // that takes no hold stops no carry.
                Err(error) => said!(
                    "{shown}'s done file in {} couldn't be held for this carry alone, so \
                     another may start it too: {error}",
                    self.handover.display()
                ),
            }
        }
        elsewhere
    }

    fn started(&mut self, one: &Done, to: &str) -> Result<(), String> {
        let from = self.read.get(&one.session).map(String::as_str);
        mark_started(&self.handover, &one.session, to, from)?;
        // Its mark keeps every carry from it now, so its hold goes:
        // kept through this carry's waits to close and be answered,
        // it failed a carry taken meanwhile of a session carried
        // again, or of the whole quest (council 000007 of 9 December
        // 2026). One whose mark couldn't be written is held on.
        self.holding.remove(&one.session);
        Ok(())
    }

    fn ties(&mut self) -> Result<Vec<Value>, String> {
        crate::swarm::records(&self.socket, crate::node::TIE_KIND, TIES_WITHIN)
            .map_err(|error| error.to_string())
    }

    fn cells(&mut self) -> Result<Vec<Value>, String> {
        crate::swarm::records(&self.socket, crate::node::CELL_KIND, TIES_WITHIN)
            .map_err(|error| error.to_string())
    }

    fn formed(&mut self) -> Result<Vec<Value>, String> {
        crate::swarm::records(&self.socket, crate::networks::FORMED, TIES_WITHIN)
            .map_err(|error| error.to_string())
    }

    fn quests(&mut self) -> Result<Vec<Value>, String> {
        crate::swarm::records(&self.socket, "quest", TIES_WITHIN).map_err(|error| error.to_string())
    }

    fn bring(&mut self, brought: &Brought) -> Result<(), String> {
        put_brought(&self.handover, brought)
    }

    fn forget(&mut self, keeping: &BTreeSet<String>) -> Result<Vec<String>, String> {
        forget_stale(&self.handover, keeping)
    }

    fn carry_rest(&mut self, quest: &str, to: &str) -> Result<(), String> {
        let ran = Command::new(PI_CARRY)
            .args([quest, "--to", to])
            .output()
            .map_err(|error| format!("{PI_CARRY} didn't run: {error}"))?;
        if ran.status.success() {
            Ok(())
        } else {
            let (said, errors) = (&ran.stdout, &ran.stderr);
            Err(rest_failed(&self.handover, said, errors, ran.status))
        }
    }

    fn shareable(&mut self, quest: &str) -> Result<(), String> {
        self.shares
            .shareable(quest)
            .map_err(|error| error.to_string())
    }

    fn going(&mut self, done: &[Done], to: &str) -> Result<(), String> {
        for one in done {
            let Some(from) = self.read.get(&one.session) else {
                return Err(format!(
                    "the done file of {} wasn't read here as this carry gathered them, so \
                     no mark can say which done file goes",
                    escaped_and_cut(&one.session, STRAY_NAMED)
                ));
            };
            mark_going(&self.handover, &one.session, to, from)?;
        }
        Ok(())
    }

    fn share(&mut self, quest: &str, to: &str) -> Result<(), String> {
        debug_assert_eq!(quest, self.quest, "a carry shares its own quest");
        self.gave = Gave::Nothing;
        let scratch = ["handover".to_owned()];
        // Asked again, since the node may have opened again since the
        // carry found `to` in reach, and knows no worker till it is back.
        // Refused in words of its own, since by now the sessions have
        // carried into the handover, so it says where they wait.
        let (here, linked) = self.here_and(to)?;
        if out_of_reach(linked.as_ref()) {
            return Err(format!(
                "{to} went out of reach once the carry found it, so {quest} isn't shared \
                 there; its sessions wait in the handover here, so carry again once {to} is \
                 back, or carry to another machine"
            ));
        }
        let guarded = self.guarded().clone();
        let beside = workers_beside(here.as_ref(), linked.as_ref(), &guarded);
        let by_way = linked.as_ref().is_some_and(|one| one.worker);
        // Kept as this look read the two, so the carry's steps ask
        // the node no second time which it is.
        let first = started_first(here.as_ref(), linked.as_ref(), &guarded);
        self.first = first.then(|| to.to_owned());
        let shared = match (linked.as_ref()).map_or(Lent::Not, |one| Lent::of(one, &guarded)) {
            // A room is one of the person's own to a carry, but its link is
            // a worker's, which serves only what it was given. A worker
            // beside this one is given it likewise: on 8 December 2026 a
            // carry between two rooms only offered its quest, and its
            // handover never crossed.
            Lent::Not if !beside && !by_way => self.shares.offer(quest, &scratch),
            Lent::TakesNone => return Err(ground::takes_none(to)),
            lent @ (Lent::Not | Lent::TakesCarries) => {
                // Named as it was before a room beside was given a
                // quest, where it was given one then.
                let what = if lent == Lent::TakesCarries {
                    "a worker"
                } else if by_way {
                    "a room lent for agents"
                } else {
                    "a worker as this machine is"
                };
                // The whole handover, every machine's, since a worker's
                // link may serve any of it. Found only once the sessions have
                // carried into it, so the refusal says where they wait.
                let handover = self.shares.scratch.join(quest).join("handover");
                let found = secrets::first_in(&handover).map_err(|error| {
                    format!("{quest}'s handover can't be told free of secrets: {error}")
                })?;
                if let Some(secret) = found {
                    return Err(format!(
                        "{} names a secret, so {quest} isn't given to {to}, {what}; its \
                         sessions wait in the handover here, so take the secret out and carry \
                         again, or carry to a machine of the person's own",
                        secret.display()
                    ));
                }
                // To write, since the session arriving there writes the
                // quest it came with. Given so already, its mark is left
                // as it stands, so a carry made again never reads for a
                // moment as given only to read. Given nothing of it
                // before, the gift is this carry's own, to take back
                // should the share fail ([`Hands::gift_back`]).
                let mut own = false;
                let given = self.shares.offer(quest, &scratch).and_then(|said| {
                    own = self
                        .shares
                        .give_to_write_for_a_carry(to, quest, &self.carry)
                        .map_err(|error| {
                            io::Error::new(
                                error.kind(),
                                format!(
                                    "{quest} is shared with this machine's links, but the \
                                 mark giving it to {to} to write couldn't be written, \
                                 so what a session there wrote of it wouldn't come \
                                 back; its sessions wait in the handover here, so \
                                 carry again once it can be, or take back what of \
                                 it was given with `mycelium unshare {quest} --from \
                                 {to}`: {error}"
                                ),
                            )
                        })?;
                    Ok(said)
                });
                // Said with how it is taken back, since once shared it
                // stands whether the carry's later steps start a session
                // there or not.
                if given.is_ok() {
                    self.gave = if own { Gave::Own } else { Gave::Stood };
                    let unless = if own {
                        "this carry takes it back if it can't share the quest there, and \
                         otherwise it"
                    } else {
                        "it"
                    };
                    said!(
                        "mycelium: {quest} given to {to}, {what}, to write, for a carry; \
                         {unless} stays so until the quest ends or `mycelium unshare {quest} \
                         --from {to}`"
                    );
                    // A person's word took it back and none gave it
                    // by hand since, and this gives it again unasked
                    // of them, so it is said: what a carry gives
                    // lifts nothing for that room's own seats, and
                    // they may want it taken back.
                    if let Ok(Some(at)) = self.shares.taken_back(to, quest)
                        && !self.shares.given_by_hand_since(to, quest)
                    {
                        said!(
                            "mycelium: {quest} was taken back from {to} here at {at}, and \
                             this carry gives {to} it to write again; {to}'s own seats \
                             still start none of it here until a person shares it with \
                             {to} by hand"
                        );
                    }
                }
                given
            }
        };
        shared.map(|_| ()).map_err(|error| error.to_string())
    }

    fn start(&mut self, start: Start) -> Result<Started, String> {
        match self.ask(&Request::Start(start))? {
            Response::Started(started) => Ok(*started),
            other => Err(format!("the node answered {other:?} for a start")),
        }
    }

    fn takes(&mut self, taking: &Taking) -> Result<(), Untaken> {
        // Said of these hands, whatever the carry's steps built.
        let takes = Request::Takes(Taking {
            proven: self.proven,
            ..taking.clone()
        });
        if let Some(asking) = &self.asking {
            return untaken(asking(&takes));
        }
        let answer = Client::connect(&self.socket)
            .and_then(|mut client| client.ask(&takes))
            .map_err(|error| Untaken::Unasked(format!("it didn't answer: {error}")))?;
        untaken(answer)
    }

    fn wait(&mut self) -> bool {
        if Instant::now() >= self.until || self.stopped() {
            return false;
        }
        thread::sleep(LOOK_EVERY);
        true
    }

    fn wait_afresh(&mut self) {
        let now = Instant::now();
        let most = *self.afresh_by.get_or_insert(now + ANSWERED_AT_MOST);
        self.until = (now + ANSWERED_WITHIN).min(most);
    }

    /// Read from the quest's ledger as last kept, holding and scanning
    /// nothing, so a wait's looks take nothing from the links that
    /// carry it. The pieces it counts are those this process's links
    /// sent, so the node's own carry sees a large file move and a
    /// command's sees files land whole only. One that can't be read
    /// tells nothing.
    fn owed(&mut self, quest: &str, to: &str) -> Option<Uncrossed> {
        crate::share::crossing::owed(&self.shares, quest, to)
            .ok()
            .flatten()
    }

    fn hold_wait(&mut self) -> bool {
        if self.held.is_none() {
            self.hold_afresh();
        }
        let ended = self.held.is_none_or(|(until, _)| Instant::now() >= until);
        if ended || self.stopped() {
            return false;
        }
        thread::sleep(LOOK_EVERY);
        // What the other machine took to hold them is none of the
        // time the sessions here have to carry and to end.
        self.until += LOOK_EVERY;
        true
    }

    fn hold_afresh(&mut self) {
        let now = Instant::now();
        let most = self.held.map_or(now + HELD_AT_MOST, |(_, most)| most);
        self.held = Some(((now + HELD_WITHIN).min(most), most));
    }

    /// Asked of this machine's gifts only where the last share gave
    /// `to` the quest to write: a carry that gave nothing has none
    /// to say stands, and fails on no gifts it never touched.
    fn gift_stands(&mut self, quest: &str, to: &str) -> Result<(), String> {
        if self.gave == Gave::Nothing {
            return Ok(());
        }
        let said = self.shares.carrys_gift_stands(to, quest);
        if said.is_ok() {
            self.gave = Gave::Stood;
        }
        said.map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => format!(
                "{to} is no longer given it to write, which a person or another carry \
                 took back as this one waited"
            ),
            _ => format!(
                "what {to} was given of it to write couldn't be said to stand ({error}), \
                 and a carry that failed later might then take it from under a session \
                 started there"
            ),
        })
    }

    /// Asked of this machine's gifts only where the last share made
    /// `to` a gift of this carry's own.
    fn gift_back(&mut self, quest: &str, to: &str) -> Result<bool, String> {
        if self.gave != Gave::Own {
            return Ok(false);
        }
        self.shares
            .take_back_a_carrys_gift(to, quest, &self.carry)
            .map_err(|error| error.to_string())
    }

    /// As the last [`Hands::share`] with `to` read it
    /// ([`started_first`]), and none where these hands shared with
    /// no such machine, so its done files are waited for.
    fn started_first(&mut self, to: &str) -> bool {
        self.first.as_deref() == Some(to)
    }

    /// Read from the quest's ledger as last kept, as [`Self::owed`]
    /// is, and each done file from this disk as a carry reads one to
    /// start from ([`plain`], [`Plain::whole`]), so nothing left at a
    /// done file's name holds a look or floods it: one that can't be
    /// read so is owed.
    fn done_owed(&mut self, quest: &str, to: &str, done: &[Done]) -> Result<Vec<String>, String> {
        let here = self.handover.file_name().and_then(OsStr::to_str);
        let here = here.ok_or_else(|| format!("{quest}'s handover here has no name"))?;
        let read = self.done_read(done);
        let read: Vec<(&str, Option<&str>)> = read
            .iter()
            .map(|(session, hash)| (*session, hash.as_deref()))
            .collect();
        match crate::share::crossing::done_owed(&self.shares, quest, (here, to), &read) {
            Ok(Some(owed)) => Ok(owed),
            // One that has said nothing of the quest holds none of it.
            Ok(None) => Ok(done.iter().map(|one| one.session.clone()).collect()),
            Err(error) => Err(format!("{quest}'s ledger can't be read: {error}")),
        }
    }

    /// Read as [`Self::done_owed`] reads: each done file from this
    /// disk, and the quest's ledger as last kept. Not so where the
    /// handover here has no name or the ledger can't be read, since
    /// nothing then proves this machine's part.
    fn done_stands(&mut self, quest: &str, done: &[Done]) -> bool {
        let Some(here) = self.handover.file_name().and_then(OsStr::to_str) else {
            return false;
        };
        let read = self.done_read(done);
        let read: Vec<(&str, Option<&str>)> = read
            .iter()
            .map(|(session, hash)| (*session, hash.as_deref()))
            .collect();
        crate::share::crossing::done_looked(&self.shares, quest, here, &read).unwrap_or(false)
    }

    fn note(&mut self, line: &str) {
        said!("mycelium: {line}");
    }

    fn clock(&self) -> crate::timings::Clock {
        crate::timings::clock()
    }

    fn stopped(&self) -> bool {
        self.stopped
            .as_ref()
            .is_some_and(|it| it.load(Ordering::Relaxed))
    }
}

/// What a done file's name ends with, after its session's id.
pub const DONE: &str = ".done.json";

/// What the mark that a done file's session started ends with.
pub const STARTED: &str = ".started";

/// What the mark that a carry takes a done file's session to a
/// machine ends with ([`mark_going`]).
pub const GOING: &str = ".going";

/// What a refusal's file name ends with, after its session's id.
const REFUSED: &str = ".refused.json";

/// A refusal as the harness writes it: the session, why, and when.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Refusal {
    session: String,
    why: String,
    at: jiff::Timestamp,
}

/// Asks the node at `socket` to carry `quest` to `to`, the machine
/// that node runs on, in the person's one act, as a launcher asks it
/// over the daemon interface ([`crate::daemon`]): the node finds the
/// one machine the quest's sessions run on and has it carried from
/// there, asking that machine back over its link where it is another.
/// This is what `mycelium carry` does where it is typed on the
/// machine it names: a carry's steps run where the sessions are, so
/// run here they found none of a quest whose sessions run on a room.
/// The node takes the ask only from the person's own login, so an
/// agent's process that types it is refused there as at the
/// launcher's door. Answers where its sessions went, as the node
/// says it, and waits for as long as the node takes to answer. The
/// carry is the node's once it is asked: ending this wait doesn't
/// stop it.
///
/// # Errors
///
/// When no node answers at the socket or it couldn't be asked, naming
/// the socket; when it was asked and its answer was lost, saying the
/// carry may still be under way ([`asked_and_lost`]); or when it
/// refuses, in the node's own words.
pub fn asked_back(socket: &Path, quest: &str, to: &str) -> Result<Value, String> {
    asked_of_its_node(socket, (quest, to), None)
}

/// Asks the node at `socket` to have the one seat of `quest` carried
/// to the room `to` by the room it runs on, for the reason `why`, as
/// a program on the machine that made both rooms asks it over the
/// daemon interface ([`crate::daemon`]): [`asked_back`]'s ask said
/// with `why`. The node asks that room once and answers what its
/// node answered; the carry is that room's node's once its seat is
/// told, so ending this wait doesn't stop it.
///
/// # Errors
///
/// As [`asked_back`] says.
pub fn asked_for_a_reason(
    socket: &Path,
    (quest, to): (&str, &str),
    why: &str,
) -> Result<Value, String> {
    asked_of_its_node(socket, (quest, to), Some(why))
}

/// What the node at `socket` answers a carry of `quest` to `to`
/// asked over the daemon interface, with `why` where one is given.
fn asked_of_its_node(
    socket: &Path,
    (quest, to): (&str, &str),
    why: Option<&str>,
) -> Result<Value, String> {
    use std::io::{BufRead, BufReader, Write};
    let at = socket.display();
    let mut node = std::os::unix::net::UnixStream::connect(socket)
        .map_err(|error| format!("no node answers at {at}: {error}"))?;
    let mut carry = serde_json::json!({"id": 1, "ask": "carry", "quest": quest, "to": to});
    if let Some(why) = why {
        carry["why"] = why.into();
    }
    for ask in [serde_json::json!({"id": 0, "ask": "hello"}), carry] {
        writeln!(node, "{ask}")
            .map_err(|error| format!("the node at {at} wasn't asked the carry: {error}"))?;
    }
    for line in BufReader::new(node).lines() {
        let line = line.map_err(|error| {
            asked_and_lost(quest, to, &format!("its answer wasn't read ({error})"))
        })?;
        // The hello's answer, and whatever else isn't the carry's.
        let Ok(answer) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if answer.get("id").and_then(Value::as_u64) != Some(1) {
            continue;
        }
        if let Some(carried) = answer.get("carried") {
            return Ok(carried.clone());
        }
        let refused = answer.pointer("/error/message").and_then(Value::as_str);
        return Err(refused.map_or_else(
            || format!("the node answered the carry with {answer}, not where its sessions went"),
            str::to_owned,
        ));
    }
    Err(asked_and_lost(quest, to, "hung up before it answered"))
}

/// What [`asked_back`] says where the node was asked to carry `quest`
/// to `to` and its answer never came, `how` saying which way: the
/// node carries on without whoever asked, so this tells a carry asked
/// and lost from one never asked, and says what shows where the
/// quest's sessions are.
fn asked_and_lost(quest: &str, to: &str, how: &str) -> String {
    format!(
        "the node was asked to carry {quest} to {to}, and {how}; the carry may still be \
         under way in the node: `mycelium sessions` says where the quest's sessions run"
    )
}

/// Carries `quest` from `here` to `to` as the person asks, through the
/// node at `socket` with the quest's share in `shares`, answering the
/// carry's last line, where each session went. It waits as `mycelium
/// carry` does, for each session to carry itself and end, so it blocks
/// for minutes.
///
/// # Errors
///
/// Why it went no further, as the step that failed said it, less
/// the opening of a line that opens as a find's own does where its
/// starts weren't found taken.
pub fn for_the_person(
    socket: PathBuf,
    shares: Places,
    names: (&str, &str, &str),
    guarded: Guarded,
) -> Result<Value, String> {
    let hands = Through::new(socket, shares, names.0, PATIENCE);
    carried(hands.guarding(guarded), names)
}

/// Carries a quest as [`for_the_person`] does, as the end of a link
/// whose other end asked it for the person. Where `vouched`, the hands
/// say of the tell and the takes they put to this machine's node that
/// a link proved them ([`Through::proven`]): the end says so only of
/// the machine that made this one, over a link its key proved, whose
/// node said it checked the person asked. Where not, it carries as
/// [`for_the_person`] does.
///
/// # Errors
///
/// As [`for_the_person`].
pub fn for_a_link(
    socket: PathBuf,
    shares: Places,
    names: (&str, &str, &str),
    (vouched, guarded): (bool, Guarded),
) -> Result<Value, String> {
    let hands = Through::new(socket, shares, names.0, PATIENCE).guarding(guarded);
    carried(if vouched { hands.proven() } else { hands }, names)
}

/// Carries a quest from `here` to `to` by `hands`, as the person asks,
/// answering the carry's last line or why it went no further.
fn carried(mut hands: Through, (quest, here, to): (&str, &str, &str)) -> Result<Value, String> {
    let mut last = None;
    let asked = super::Asked::Person;
    let carried = super::carry(&mut hands, quest, here, to, asked, &mut |line| {
        last = Some(line.clone());
    });
    if let Ok(carried) = carried {
        return serde_json::to_value(carried).map_err(|error| error.to_string());
    }
    let said = |field| {
        last.as_ref()
            .and_then(|line: &Value| line.get(field)?.as_str().map(str::to_owned))
            .unwrap_or_default()
    };
    Err(format!(
        "{}{}",
        failed_at(quest, to, &said("step")),
        super::untaken::behind_a_frame(&said("said"), quest, to)
    ))
}

/// The refusals in `handover` written since `since`, by session: each
/// file changed since, or stamped a little behind ([`changed`]), saying
/// a time since, whose session is the one its name gives. One changed
/// longer before is passed over unread, whatever it holds, and one
/// stamped behind that says a time before is an earlier carry's,
/// whoever it names. One that can't be read is passed over this
/// time and read again at the next look, so a refusal caught half
/// written still gives its reason once whole, though the harness writes
/// each whole, beside it and renamed into place. One whose opening
/// failed though it may be there, or whose reading
/// failed once it was open, is passed over so too, and named beside
/// them with why ([`Hands::refusals_unread`]): nothing is known of
/// what its session meant, and until the change after 7 December
/// 2026's nothing said so. Any other that names
/// another session than its file stops the carry, since it can't be
/// told whose it is, and so does one too long to read; what stands at
/// a refusal's name and is no file is passed over ([`changed`]), and
/// so is one filed under what could be no session's id
/// ([`names_a_mark`]), as a done file so named starts nothing: until
/// the change after 7 December 2026's any name ending as a refusal's
/// does was read, and opened the carry's failure as it stood.
fn looked(handover: &Path, since: jiff::Timestamp) -> Result<(Vec<Refused>, Unread), String> {
    let entries = match fs::read_dir(handover) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok((Vec::new(), Vec::new()));
        }
        Err(error) => return Err(format!("{}: {error}", handover.display())),
    };
    let (mut refused, mut unread) = (Vec::new(), Vec::new());
    for entry in entries.flatten() {
        let path = entry.path();
        let named = path.file_name().and_then(OsStr::to_str).unwrap_or("");
        let Some(session) = named.strip_suffix(REFUSED) else {
            continue;
        };
        if !names_a_mark(session) {
            continue;
        }
        let session = session.to_owned();
        match refusal(&path, &session, since)? {
            Look::Nothing => {}
            Look::Refuses(why) => refused.push(Refused { session, why }),
            Look::Unread(why) => unread.push((session, why)),
        }
    }
    refused.sort_by(|one, other| one.session.cmp(&other.session));
    unread.sort();
    Ok((refused, unread))
}

/// The sessions whose refusals a look couldn't read, each with why
/// ([`looked`]).
type Unread = Vec<(String, String)>;

/// The refusals [`looked`] finds in `handover` written since `since`,
/// without those it couldn't read.
#[cfg(test)]
fn refusals(handover: &Path, since: jiff::Timestamp) -> Result<Vec<Refused>, String> {
    looked(handover, since).map(|(refused, _)| refused)
}

/// What a look at one refusal gives the hands ([`refusal`]).
enum Look {
    /// Nothing of this carry's: it changed before, isn't whole yet or
    /// says a time before.
    Nothing,
    /// Its session refuses, with why.
    Refuses(String),
    /// Its opening failed though it may be there, or its reading
    /// once it was open, with why.
    Unread(String),
}

/// What the refusal at `path`, named for `session`, gives a carry
/// begun at `since`, as [`looked`] reads each.
fn refusal(path: &Path, session: &str, since: jiff::Timestamp) -> Result<Look, String> {
    let (stands, changed) = match changed(path, since) {
        Ok(Some(found)) => found,
        Ok(None) => return Ok(Look::Nothing),
        Err(why) => return Ok(Look::Unread(why)),
    };
    match weighed(stands, path, session, (changed, since)) {
        Weighed::Own(one) if one.at >= since => Ok(Look::Refuses(one.why)),
        Weighed::Anothers(error) => Err(error),
        Weighed::Failed(why) => Ok(Look::Unread(why)),
        Weighed::Own(_) | Weighed::Unread | Weighed::Earlier => Ok(Look::Nothing),
    }
}

/// How the change time of a file there stands to a carry's start.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Changed {
    /// At or after it.
    Since,
    /// Before it, by [`STAMPED_BEHIND`] at most.
    Behind,
}

/// How far behind the clock a file's change time may be stamped: the
/// kernel stamps it from its tick, up to a tick behind the clock a
/// carry's start is read from, and some filesystems keep whole seconds,
/// or two.
const STAMPED_BEHIND: jiff::SignedDuration = jiff::SignedDuration::from_secs(2);

/// The file at `path`, where one is there and changed since `since`,
/// or within [`STAMPED_BEHIND`] before it, and which: a refusal written
/// as its carry began may be stamped before that start, and read as
/// changed before it would be passed over at every look. So the
/// change time only spares reading what an earlier carry left, and the
/// time a refusal says is what tells whose it is.
///
/// It is opened as a done file is ([`plain`]), and its change time is
/// that of what was opened, so what is weighed is what was stamped.
/// Anything else at a refusal's name, a link, a pipe or a folder, is
/// as nothing there: a harness writes each refusal as a file, whole,
/// and until 7 December 2026 a pipe left there held whoever read it,
/// the hands at every look and the node at every judgement.
///
/// An opening that fails though a file may be there ([`Unopened`])
/// is an error, with why: nothing is known of the file, nor that
/// none is there. Until the change after 7 December 2026's it was
/// taken as no file, so a node out of descriptors, or kept from the
/// file, let go of what it held of it and said it again after each
/// such failure, and nothing said a refusal was hidden behind it.
fn changed(path: &Path, since: jiff::Timestamp) -> Result<Option<(Plain, Changed)>, String> {
    let stands = match opened(path) {
        Ok(stands) => stands,
        Err(Unopened::Nothing(_)) => return Ok(None),
        Err(Unopened::Failed(why)) => return Err(why),
    };
    let Some(changed) = stands
        .kind
        .modified()
        .ok()
        .and_then(|changed| jiff::Timestamp::try_from(changed).ok())
    else {
        return Ok(None);
    };
    let behind = since.duration_since(changed);
    let changed = if behind <= jiff::SignedDuration::ZERO {
        Changed::Since
    } else if behind <= STAMPED_BEHIND {
        Changed::Behind
    } else {
        return Ok(None);
    };
    Ok(Some((stands, changed)))
}

/// What a carry makes of the refusal at its session's name, as both
/// its readers weigh it ([`weighed`]).
enum Weighed {
    /// Not there, or not whole yet.
    Unread,
    /// Opened, and its reading failed, with why: nothing is known of
    /// what its session meant by it, nor that it meant nothing.
    Failed(String),
    /// Its session's own, whatever time it says.
    Own(Refusal),
    /// Another session's by the name it says, and an earlier carry's
    /// by its time: it stops this carry no more than one changed long
    /// before, and is no less another's for that.
    Earlier,
    /// Another session's, or longer than is read of one, so whose it
    /// is can't be told, with why.
    Anothers(String),
}

/// The refusal that `stands` at `path`, named for `session`, as a
/// carry begun at `since` weighs one `changed` so: its own, another's,
/// one too long to read ([`said`]), or, where it
/// was stamped behind the start and says a time before it, an earlier
/// carry's though it names another. Its change time doesn't place such
/// a file in this carry, so only the time it says can, and until 7
/// December 2026 what an earlier carry left naming another session
/// stopped a carry ordered within two seconds of it.
fn weighed(
    stands: Plain,
    path: &Path,
    session: &str,
    (changed, since): (Changed, jiff::Timestamp),
) -> Weighed {
    let one = match said(stands, path) {
        Ok(Some(one)) => one,
        Ok(None) => return Weighed::Unread,
        Err(Unsaid::Failed(why)) => return Weighed::Failed(why),
        Err(Unsaid::Long(error)) => return Weighed::Anothers(error),
    };
    let earlier = changed == Changed::Behind && one.at < since;
    match own(one, path, session) {
        Ok(one) => Weighed::Own(one),
        Err(_) if earlier => Weighed::Earlier,
        Err(error) => Weighed::Anothers(error),
    }
}

/// The refusal at `path`, named for `session`: nothing while no file
/// is there or it isn't whole yet, and an error when it names
/// another session, is too long to read, or its opening or its
/// reading failed ([`Unopened`], [`said`]).
fn own_refusal(path: &Path, session: &str) -> Result<Option<Refusal>, String> {
    let stands = match opened(path) {
        Ok(stands) => stands,
        Err(Unopened::Nothing(_)) => return Ok(None),
        Err(Unopened::Failed(why)) => return Err(why),
    };
    said(stands, path)
        .map_err(|(Unsaid::Failed(error) | Unsaid::Long(error))| error)?
        .map(|one| own(one, path, session))
        .transpose()
}

/// Why nothing can be told of what a refusal says ([`said`]).
enum Unsaid {
    /// Its reading failed once it was open, with why, as it is said
    /// of the file.
    Failed(String),
    /// It is longer than is read of one, with the error that says so
    /// and names it.
    Long(String),
}

/// What the refusal that `stands` at `path` says, or nothing while it
/// isn't whole, so it is read again at the next look, as the done
/// file beside it is. A reading that fails once it is open says
/// nothing of what its session meant, and not that it meant nothing:
/// it is read again at the next look too, and kept apart with why, so
/// its readers can say so and let go of nothing they hold of the
/// file. Until the change after 7 December 2026's it was taken as a
/// file not whole, which hid a refusal behind a disk that kept
/// failing and had what was said of the file said again after each
/// failure. One longer than is read of a done file
/// ([`DONE_LARGEST`]) is an error: a session meant something by it
/// that can't be told, so it stops the carry as one naming another
/// session does, and nothing of it is kept or quoted. It stops each
/// carry of its session until it is moved, so the error says to.
///
/// Why it refused is its writer's words, as the session it names is,
/// and both readers say it on, so it is escaped and cut here
/// ([`escaped_and_cut`], [`WHY_SAID`]): until the change after 7
/// December 2026's it went on whole and as it stood.
fn said(stands: Plain, path: &Path) -> Result<Option<Refusal>, Unsaid> {
    match stands.whole() {
        Ok(read) => Ok(serde_json::from_slice::<Refusal>(&read)
            .ok()
            .map(|one| Refusal {
                why: escaped_and_cut(&one.why, WHY_SAID),
                ..one
            })),
        Err(unread @ Unwhole::Unread(_)) => Err(Unsaid::Failed(unread.why())),
        Err(long @ Unwhole::Long) => Err(Unsaid::Long(format!(
            "{} is read as no session's refusal, since {}: move it out of the handover",
            named(path),
            long.why()
        ))),
    }
}

/// `path`, a refusal's, as an error of it names it: its folder as it
/// is, and its file's name, a session's words, escaped and cut as a
/// stray done file's is ([`escaped_and_cut`]).
fn named(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let name = escaped_and_cut(&name, STRAY_NAMED);
    match path.parent() {
        Some(folder) => folder.join(&name).display().to_string(),
        None => name,
    }
}

/// The refusal `one` read at `path` as `session`'s own, or an error
/// when it names another session. The name it says is its writer's
/// words, so it is escaped and cut as a done file's is
/// ([`escaped_and_cut`]).
fn own(one: Refusal, path: &Path, session: &str) -> Result<Refusal, String> {
    if one.session != session {
        return Err(format!(
            "{} names {}, not its own session, so whose refusal it is can't be told",
            named(path),
            escaped_and_cut(&one.session, STRAY_NAMED)
        ));
    }
    Ok(one)
}

/// Where `host`'s sessions of `quest` hand over, under the quests'
/// `scratch`.
#[must_use]
pub fn handover(scratch: &Path, quest: &str, host: &str) -> PathBuf {
    scratch.join(quest).join("handover").join(short_host(host))
}

/// Why a carry stands refused when its session's refusal is there but
/// can't be told as its own, said plainly rather than as the reader's
/// error, path and all.
pub const UNREADABLE_REFUSAL: &str = "its refusal couldn't be read";

/// Why `session` refused a carry in `handover` since `since`, when it
/// did: [`UNREADABLE_REFUSAL`] when its refusal there can't be told as
/// its own, since its session meant one, handing `say` the reader's
/// error, path and all, so it can still be found, once until it reads
/// again, as `unreadable` keeps it. What is kept is one error a file
/// ([`Unreadable::first_of`]), so a refusal written again naming
/// another session, the same or a new one each time, or grown too
/// long, is the outage already said, and is said no more while that
/// is held. One whose opening fails though it may be there, or whose
/// reading fails once it is open, refuses nothing,
/// since nothing is known of it: `say` is handed that once too, and
/// what is held of the file stays held until it reads. That line is
/// held apart from what the file reads as: once it reads, and can't
/// be told, `say` is handed the reader's error all the same.
pub fn refused(
    handover: &Path,
    session: &str,
    since: jiff::Timestamp,
    unreadable: &Unreadable,
    say: impl FnOnce(&str),
) -> Option<String> {
    let path = handover.join(format!("{session}{REFUSED}"));
    // Each error names the file first.
    let about = named(&path);
    // Nothing is known of one that can't be opened or read, so its
    // session refuses nothing and what is held of the file stays
    // held; it is one outage more where none is, said once until the
    // file reads again.
    let failed = |why: &str| {
        format!(
            "{about}{FAILED}, since {why}: what its session meant by it isn't known \
             until it reads"
        )
    };
    let found = match changed(&path, since) {
        Ok(found) => found,
        Err(why) => {
            let error = failed(&why);
            if unreadable.first_of(&about, &error) {
                say(&error);
            }
            return None;
        }
    };
    let Some((stands, changed)) = found else {
        // Passed over, it's read only while an outage of it is held, to
        // learn whether that outage ended, whoever asks: it has once the
        // file is gone, unfinished or its own, and an opening or a
        // reading that fails says none of those.
        if unreadable.holds(&about) && own_refusal(&path, session).is_ok() {
            unreadable.read_again(&about);
        }
        return None;
    };
    match weighed(stands, &path, session, (changed, since)) {
        Weighed::Unread => {
            // Not another's now, so a later outage is said again.
            unreadable.read_again(&about);
            None
        }
        Weighed::Own(one) => {
            // Read, so a later outage of it is said again, though its
            // error be the same.
            unreadable.read_again(&about);
            (one.at >= since).then_some(one.why)
        }
        // Another's still, which a carry kept beside this one may be
        // stopped by: what was said of it is held, or that carry would
        // say it again at every judgement (7 December 2026).
        Weighed::Earlier => None,
        Weighed::Failed(why) => {
            let error = failed(&why);
            if unreadable.first_of(&about, &error) {
                say(&error);
            }
            None
        }
        Weighed::Anothers(error) => {
            // It read, so a reading that failed is no longer what is
            // held of it: what it reads as is said, though that was.
            unreadable.read_at_last(&about);
            if unreadable.first_of(&about, &error) {
                say(&error);
            }
            Some(UNREADABLE_REFUSAL.to_owned())
        }
    }
}

/// What the node says of a refusal whose reading failed, after the
/// file's name: what [`Unreadable::read_at_last`] knows such a line
/// by among what is held.
const FAILED: &str = " is read as nothing this time";

/// The errors of the refusals that couldn't be read, each said once
/// until what it was about reads again ([`Unreadable::read_again`]),
/// since the carries are judged again each time they're asked for.
#[derive(Debug, Default)]
pub struct Unreadable(Mutex<BTreeSet<String>>);

impl Unreadable {
    /// Whether `error` is said for the first time.
    pub fn first(&self, error: &str) -> bool {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(error.to_owned())
    }

    /// Whether `error`, which begins with `about`, is the first said
    /// of what it is about since that read again: one error is held
    /// of each, so what can't be read in a new way each time it is
    /// asked for, as a file its writer changes may, is said once and
    /// kept once.
    pub fn first_of(&self, about: &str, error: &str) -> bool {
        let mut said = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        !said.iter().any(|one| one.starts_with(about)) && said.insert(error.to_owned())
    }

    /// Whether an error said that begins with `about` is held.
    #[must_use]
    pub fn holds(&self, about: &str) -> bool {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .any(|said| said.starts_with(about))
    }

    /// Forgets each error said that begins with `about`, once what it
    /// was about reads again, so a later failure to read it is said
    /// again, though its error be the same.
    pub fn read_again(&self, about: &str) {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .retain(|said| !said.starts_with(about));
    }

    /// Forgets that a reading of `about` failed, once it reads as a
    /// file that still can't be told: that is another outage, and
    /// the one line that says what is wrong with the file. Until 7
    /// December 2026 the failed reading stayed held as the file's one
    /// error, so what it then read as was never said (our round on
    /// #1564, F1, F7, F13, F16). What else is held of it stays.
    pub fn read_at_last(&self, about: &str) {
        let failed = format!("{about}{FAILED}");
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .retain(|said| !said.starts_with(&failed));
    }
}

/// How far ahead of this machine's clock a done file may say it was
/// written and be held to it: its harness reads the same clock, so a
/// time further ahead is only its writer's word.
const SAID_AHEAD: jiff::SignedDuration = jiff::SignedDuration::from_secs(2);

/// Whether `session` wrote its done file in `handover` since `since`, as
/// a session leaving does.
///
/// The time the done file says it was written, `at`, is what tells,
/// where it says one: a file's change time may be stamped behind the
/// clock ([`STAMPED_BEHIND`]), so until 7 December 2026 a session that
/// left within that of its carry's start read as never having left,
/// and a done file an earlier carry left, touched since, as leaving.
/// A done file is held to that time only where it is its session's
/// own by the name it says and the time is no further ahead of this
/// machine's clock than [`SAID_AHEAD`]. Any other, one an older
/// harness wrote among them, is judged by when it changed, as each
/// was before.
///
/// It is opened as every reader of a done file opens it ([`plain`]),
/// so a link, a pipe or a folder at its name is no session leaving.
#[must_use]
pub fn left(handover: &Path, session: &str, since: jiff::Timestamp) -> bool {
    left_at(handover, session).is_some_and(|at| at >= since)
}

/// When `session` left for a carry by its done file in `handover`,
/// as [`left`] reads one; none where no such file stands.
#[must_use]
pub fn left_at(handover: &Path, session: &str) -> Option<jiff::Timestamp> {
    let stands = plain(&handover.join(format!("{session}{DONE}"))).ok()?;
    let changed = stands
        .kind
        .modified()
        .ok()
        .and_then(|changed| jiff::Timestamp::try_from(changed).ok());
    let now = jiff::Timestamp::now();
    let said = stands
        .whole()
        .ok()
        .and_then(|read| serde_json::from_slice::<Value>(&read).ok())
        .filter(|done| done["session"] == session)
        .and_then(|done| done["at"].as_str()?.parse::<jiff::Timestamp>().ok())
        .filter(|at| at.duration_since(now) <= SAID_AHEAD);
    said.or(changed)
}

/// Where `session`'s start on another machine is marked in
/// `handover` ([`mark_started`]): the machine the mark names, where
/// it names one, and when it was written. None where no mark stands,
/// it is no plain file, or it is another session's.
#[must_use]
pub fn started_on(handover: &Path, session: &str) -> Option<(Option<String>, jiff::Timestamp)> {
    if !names_a_mark(session) {
        return None;
    }
    let stands = plain(&handover.join(format!("{session}{STARTED}"))).ok()?;
    let at = jiff::Timestamp::try_from(stands.kind.modified().ok()?).ok()?;
    let read = stands.whole().ok()?;
    let said = std::str::from_utf8(&read).ok()?;
    let mut lines = said.lines();
    if lines.next() != Some(session) {
        return None;
    }
    let to = lines.next().filter(|to| !to.is_empty() && !controls(to));
    Some((to.map(str::to_owned), at))
}

/// The done files in `handover` not yet started ([`Handed`]), as the
/// tests of its reading ask for them.
#[cfg(test)]
fn unstarted(handover: &Path) -> Result<Vec<(Done, String)>, String> {
    handed(handover).map(|handed| handed.unstarted)
}

/// What a handover's done files hold for a carry, each read once a
/// look, so what is carried and what is said are of the same file.
///
/// One whose start no mark could be named for is passed over, so
/// nothing of it starts: its mark is named for the session it says
/// and looked for at the name it is filed under, so where the two
/// differ, or the name holds a control character, none would ever
/// stand for it and every carry would start its session again. So is
/// one that can't be read or holds no carry's done file, which
/// anything writing in a handover can leave there. Each is passed over
/// rather than refused, since a carry reads its handover after its
/// sessions were told, and one failing then leaves them ended here
/// with none started. One a session this carry told is filed as is
/// waited on as one not yet written, since the session may write it
/// afresh, and said with why if the carry's patience ends; one such,
/// or the quest's own, passed over at a carry's last look fails it
/// there ([`Hands::unread`]).
struct Handed {
    /// Those whose sessions haven't started on another machine since
    /// they were written, by session, each with the hash of what it
    /// held as it was read here.
    unstarted: Vec<(Done, String)>,
    /// Those passed over, nothing starting from them, by name.
    strays: Vec<Stray>,
}

/// A done file nothing starts from.
struct Stray {
    /// The file's name.
    named: String,
    /// Why nothing of it starts.
    why: String,
    /// The session it is filed as, where its name could be one's.
    filed: Option<String>,
}

impl Stray {
    /// What is said of it, a done file in `handover`. Its name is
    /// another's words, so it is escaped and cut ([`escaped_and_cut`]).
    fn line(&self, handover: &Path) -> String {
        format!(
            "{} in {} starts nothing, since {}: move it out of the handover",
            escaped_and_cut(&self.named, STRAY_NAMED),
            handover.display(),
            self.why
        )
    }
}

/// Reads the done files in `handover` ([`Handed`]).
fn handed(handover: &Path) -> Result<Handed, String> {
    let entries = match fs::read_dir(handover) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let (unstarted, strays) = (Vec::new(), Vec::new());
            return Ok(Handed { unstarted, strays });
        }
        Err(error) => return Err(format!("{}: {error}", handover.display())),
    };
    let (mut unstarted, mut strays) = (Vec::new(), Vec::new());
    for entry in entries.flatten() {
        let path = entry.path();
        let named = path.file_name().and_then(OsStr::to_str).unwrap_or("");
        let Some(session) = named.strip_suffix(DONE) else {
            continue;
        };
        // Before it is read: what such a name holds is no carry's.
        let fits = names_a_mark(session);
        let read = if fits {
            read_done(handover, &path, session)
        } else {
            let why = "its name is no session's that a mark of its start could be named for";
            Some(Err(why.to_owned()))
        };
        match read {
            None => {}
            Some(Ok(one)) => unstarted.push(one),
            Some(Err(why)) => strays.push(Stray {
                named: named.to_owned(),
                why,
                filed: fits.then(|| session.to_owned()),
            }),
        }
    }
    unstarted.sort_by(|(one, _), (other, _)| one.session.cmp(&other.session));
    strays.sort_by(|one, other| one.named.cmp(&other.named));
    Ok(Handed { unstarted, strays })
}

/// The most of a done file a carry reads, as the link reads no more of
/// one to see what it names.
const DONE_LARGEST: u64 = 1 << 20;

/// What the done file at `path` holds, or why it can't be read. It is
/// opened never through a link and without waiting on a writer, what
/// was opened is what is judged ([`plain`]), and a file of more than
/// [`DONE_LARGEST`] bytes isn't read, nor more than that of one that
/// grows as it is read ([`Plain::whole`]), so nothing left at a done
/// file's name, a pipe or a link to what never ends included, holds a
/// carry or floods it.
fn done_read(path: &Path) -> Result<String, String> {
    let read = plain(path)?.whole().map_err(|unwhole| unwhole.why())?;
    String::from_utf8(read).map_err(|_| "it holds no carry's done file".to_owned())
}

#[cfg(test)]
thread_local! {
    /// Whether every file this thread reads whole ([`Plain::whole`])
    /// fails to read once open, as a disk that fails does: no file a
    /// test can leave in a handover fails so on every system.
    static READS_FAIL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
thread_local! {
    /// How many more files this thread opens by their names
    /// ([`plain`]) before each fails to open though it may be there,
    /// as one does for a node out of descriptors or on a disk that
    /// fails, or none while no open is failed: no file a test can
    /// leave in a handover fails so for every account that runs it.
    static OPENS_FAIL: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// A file a session left in a handover, opened by its name ([`plain`])
/// with what it was found to be once open.
struct Plain {
    /// The file, open for reading.
    file: fs::File,
    /// What it is, as asked of what was opened.
    kind: fs::Metadata,
}

/// Why no file is opened at a name ([`opened`]), as it is said of
/// the file.
enum Unopened {
    /// No file a session left stands there: nothing does, or what
    /// does is a link, a socket, a pipe or a folder.
    Nothing(String),
    /// Opening it failed, or asking what was opened what it is,
    /// though a file may be there: the node is out of descriptors,
    /// its account is kept from it, the disk fails. Nothing is known
    /// of the file by it, nor that none is there.
    Failed(String),
}

impl Unopened {
    /// Why, as it is said of the file.
    fn why(self) -> String {
        let (Self::Nothing(why) | Self::Failed(why)) = self;
        why
    }
}

/// The file at `path`, or why it can't be read ([`opened`]), where
/// its reader makes nothing of which.
fn plain(path: &Path) -> Result<Plain, String> {
    opened(path).map_err(Unopened::why)
}

/// The file at `path`, or why none is opened: opened never through a
/// link and without waiting on a writer, and a file, as what was
/// opened says of itself. The system's word that nothing is there,
/// that a link is, that a socket is, or that its folder is none says
/// no file is there; any other failure says nothing of that.
fn opened(path: &Path) -> Result<Plain, Unopened> {
    use rustix::{fs::OFlags, io::Errno};
    let cant = |error: &dyn std::fmt::Display| format!("it can't be read ({error})");
    #[cfg(test)]
    if let Some(more) = OPENS_FAIL.get() {
        let Some(fewer) = more.checked_sub(1) else {
            return Err(Unopened::Failed(cant(&"the disk failed")));
        };
        OPENS_FAIL.set(Some(fewer));
    }
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let opened = rustix::fs::open(path, flags, rustix::fs::Mode::empty()).map_err(|error| {
        // A socket is said as no such device, or on a Mac as not
        // supported.
        let nothing = [
            Errno::NOENT,
            Errno::LOOP,
            Errno::NOTDIR,
            Errno::NXIO,
            Errno::OPNOTSUPP,
        ];
        if nothing.contains(&error) {
            Unopened::Nothing(cant(&error))
        } else {
            Unopened::Failed(cant(&error))
        }
    })?;
    let file = fs::File::from(opened);
    let kind = file
        .metadata()
        .map_err(|error| Unopened::Failed(cant(&error)))?;
    if !kind.is_file() {
        return Err(Unopened::Nothing("it is no file".to_owned()));
    }
    Ok(Plain { file, kind })
}

/// Why a file opened in a handover isn't read whole ([`Plain::whole`]).
enum Unwhole {
    /// It holds more than [`DONE_LARGEST`] bytes.
    Long,
    /// Reading it failed, as this says.
    Unread(io::Error),
}

impl Unwhole {
    /// Why, as it is said of the file.
    fn why(&self) -> String {
        match self {
            Self::Long => format!("it is longer than the {DONE_LARGEST} bytes read of one"),
            Self::Unread(error) => format!("it can't be read ({error})"),
        }
    }
}

impl Plain {
    /// All it holds, or why that isn't read: more than
    /// [`DONE_LARGEST`] bytes, as it stood when opened or as it grew
    /// while it was read, or a read that failed.
    fn whole(self) -> Result<Vec<u8>, Unwhole> {
        use io::Read;
        if self.kind.len() > DONE_LARGEST {
            return Err(Unwhole::Long);
        }
        #[cfg(test)]
        if READS_FAIL.get() {
            return Err(Unwhole::Unread(io::Error::other("the disk failed")));
        }
        let mut read = Vec::new();
        self.file
            .take(DONE_LARGEST + 1)
            .read_to_end(&mut read)
            .map_err(Unwhole::Unread)?;
        if u64::try_from(read.len()).is_ok_and(|length| length > DONE_LARGEST) {
            return Err(Unwhole::Long);
        }
        Ok(read)
    }
}

/// What the done file at `path` in `handover`, filed as `session`'s,
/// holds for a carry: its session's carry with the hash of what it held
/// as it was read, nothing where its start is marked, or why nothing of
/// it starts. What it says of its session is another's words, so that
/// is escaped and cut ([`escaped_and_cut`]), and nothing else it holds
/// is said.
fn read_done(
    handover: &Path,
    path: &Path,
    session: &str,
) -> Option<Result<(Done, String), String>> {
    let mark = handover.join(format!("{session}{STARTED}"));
    let back = handover.join(format!("{session}{CARRY_BACK}"));
    if started_from(handover, path, session) || back_marked(path, &back) {
        return None;
    }
    let read = match done_read(path) {
        Ok(read) => read,
        Err(why) => return Some(Err(why)),
    };
    let Ok(mut one) = serde_json::from_str::<Done>(&read) else {
        return Some(Err("it holds no carry's done file".to_owned()));
    };
    if one.session != session {
        return Some(Err(format!(
            "it says its session is {}, not the one it is filed as, so no mark \
             of its start would stand for it",
            escaped_and_cut(&one.session, STRAY_NAMED)
        )));
    }
    // When it was last marked started, to the nanosecond: a carry
    // taken again before it starts sees the same, one since another.
    one.started_before = fs::metadata(&mark)
        .and_then(|file| file.modified())
        .ok()
        .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|since| since.as_nanos().to_string());
    Some(Ok((one, content(read.as_bytes()).hash)))
}

/// Marks `session`'s done file in `handover` started, with a mark beside
/// it. The done file stays where it is: `pi-carry` on the other machine
/// reads it there, and the share would carry its rename or removal there
/// as its deletion, perhaps before it had been read.
///
/// The mark is a line each: the session, the machine it started on,
/// `to`, and `from`, the hash of the done file as the carry read it.
/// The done file isn't read again here, since a session carried again
/// may have written another at its name while the start was out, which
/// this start was never of. Where `from` is unknown, or `to` is no
/// plain line, the mark is the session alone, and says nothing of
/// where: the start is marked all the same, since it happened.
fn mark_started(
    handover: &Path,
    session: &str,
    to: &str,
    from: Option<&str>,
) -> Result<(), String> {
    let plain = |line: &str| !line.is_empty() && line.trim() == line && !controls(line);
    if !names_a_mark(session) {
        return Err(format!(
            "{session:?} isn't a session's id a file can be named for"
        ));
    }
    let mark = handover.join(format!("{session}{STARTED}"));
    let said = match from {
        Some(from) if plain(to) => format!("{session}\n{to}\n{from}\n"),
        _ => format!("{session}\n"),
    };
    fs::write(&mark, said).map_err(|error| format!("{}: {error}", mark.display()))
}

/// Marks `session`'s done file in `handover` as one a carry takes to
/// `to`, with a mark beside it, before the quest is shared for that
/// carry. A handover keeps every carry made through it, and what
/// shares it sends a worker only what a carry going to that worker,
/// or started on it, names, so the carry under way says where it
/// goes before its files are asked for. A line each, as a start's
/// mark holds them: the session, `to`, and `from`, the hash of the
/// done file as the carry read it, so a mark an earlier carry left
/// stands for no done file written since. A carry made again writes
/// it again, for the machine it goes to then. It is written aside
/// and renamed into place, so the share never reads half of one.
///
/// # Errors
///
/// Where `session` is no id a file can be named for, `to` or `from`
/// is no plain line, or the mark can't be written: nothing is
/// written then, since a mark that names no machine or no done file
/// would have the carry wait for files its machine is never sent.
fn mark_going(handover: &Path, session: &str, to: &str, from: &str) -> Result<(), String> {
    let plain = |line: &str| !line.is_empty() && line.trim() == line && !controls(line);
    if !names_a_mark(session) {
        return Err(format!(
            "{session:?} isn't a session's id a file can be named for"
        ));
    }
    if !plain(to) || !plain(from) {
        return Err(format!(
            "{to:?} is no machine's name, or {from:?} no done file's hash, that a mark's \
             line can hold"
        ));
    }
    let mark = handover.join(format!("{session}{GOING}"));
    let aside = handover.join(format!(".{session}{GOING}.part"));
    // The handover is the sessions' to write too, so whatever stands
    // at the aside name is taken away and the file made new, never
    // written through.
    let _ = fs::remove_file(&aside);
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&aside)
        .and_then(|mut file| {
            io::Write::write_all(&mut file, format!("{session}\n{to}\n{from}\n").as_bytes())
        })
        .and_then(|()| fs::rename(&aside, &mark))
        .map_err(|error| {
            let _ = fs::remove_file(&aside);
            format!("{}: {error}", mark.display())
        })
}

/// How the name of the word this machine's node leaves for a session
/// whose carry failed before any start was asked ends
/// ([`mark_failed`]), after the session's id, as its done file's does.
pub const CARRY_FAILED: &str = ".carry-failed.json";

/// Takes away the word of a failed carry in `handover`
/// ([`mark_failed`]) of each of the sessions `of`, and answers the
/// sessions whose word went, in order. A carry does so of the done
/// files it holds, once it holds them and before it shares: it
/// starts, as it stands, the done file of a session at rest that a
/// failed carry left, whose word would still answer that file once
/// this carry went through and the session ran where it went (8
/// December 2026). It takes no other's, since that word still says
/// what is so, and whoever holds that done file, this machine's node
/// among them, may be bringing its session back by it: until 9
/// December 2026 a carry of all that rests took every word as it
/// gathered, that of a done file it then left to the node among
/// them, whose start then opened nothing. A folder at a word's name
/// is passed over, since nothing reads it as one.
///
/// # Errors
///
/// Where the handover can't be listed or a word can't be taken away.
pub fn forget_failed(handover: &Path, of: &BTreeSet<&str>) -> Result<Vec<String>, String> {
    let entries = match fs::read_dir(handover) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", handover.display())),
    };
    let mut gone = Vec::new();
    for entry in entries.flatten() {
        let named = entry.file_name();
        let Some(session) = named
            .to_str()
            .and_then(|name| name.strip_suffix(CARRY_FAILED))
        else {
            continue;
        };
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        if !of.contains(session) {
            continue;
        }
        match fs::remove_file(entry.path()) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(format!("{}: {error}", entry.path().display()));
            }
            _ => gone.push(session.to_owned()),
        }
    }
    gone.sort();
    Ok(gone)
}

/// How the name of the file a done file is held by ends, after a dot
/// and the session's id ([`held`]).
pub const CARRY_HELD: &str = ".carry-held";

/// How long a carry asks again for the holds others have ([`held`]),
/// across every done file it gathered and not for each. A hold just
/// let go lingers a moment where its holder was starting a program as
/// it held: the child has what its parent had open until it runs that
/// program. A carry holds until it has started from a done file, so a
/// hold not let go in this long is one. Since it is spent across them
/// all, one hold that lingers the whole of it leaves each done file
/// after it a single ask: a second that lingers in the same gather is
/// answered as held elsewhere at once (a reader's row of 9 December
/// 2026).
pub const HELD_ASKED: Duration = Duration::from_millis(500);

/// How often a hold another has is asked for again ([`held`]).
const HELD_EVERY: Duration = Duration::from_millis(25);

/// Opens the file at `path` that a done file is held by ([`held`]),
/// made where none stands: never through a link and without waiting
/// on a pipe's other end, as a done file is opened ([`opened`]), and
/// a plain file alone. The handover is the sessions' to write too,
/// so what stands at the name may be a link to a file elsewhere or a
/// pipe nobody reads: followed or waited on, a carry or the node
/// would make and lock a file outside the handover, or wait for good
/// (council 000006 of 9 December 2026). Nor is one with a second
/// name: a hard link to a file elsewhere is that file, which others
/// may lock for themselves (council 000007 of that day). It is opened
/// to read alone, which is all a lock asks, so another account's
/// file and one in a handover that can't be written are held as any;
/// one it makes is readable by every account whatever its maker's
/// umask, where the disk lets its mode be set.
fn hold_file(path: &Path) -> io::Result<fs::File> {
    use rustix::fs::{Mode, OFlags};
    use std::os::unix::fs::MetadataExt as _;
    let plain = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let readable = Mode::from_raw_mode(0o644);
    let hold = match rustix::fs::open(path, plain | OFlags::CREATE | OFlags::EXCL, readable) {
        Ok(made) => {
            // Asked for as it was made, and set past the umask only
            // where it can be: the hold is one either way.
            let _ = rustix::fs::fchmod(&made, readable);
            made
        }
        Err(rustix::io::Errno::EXIST) => rustix::fs::open(path, plain, Mode::empty())?,
        Err(error) => return Err(error.into()),
    };
    let hold = fs::File::from(hold);
    let found = hold.metadata()?;
    if !found.is_file() || found.nlink() != 1 {
        let why = "what stands at its name is no plain file of that name alone";
        return Err(io::Error::new(io::ErrorKind::InvalidInput, why));
    }
    Ok(hold)
}

/// Holds `session`'s done file in `handover` for the caller alone: a
/// carry from its gather until it marks the file started, or to its
/// end where it starts nothing of it, and this machine's node while it
/// looks at the file and starts its session here again. It answers
/// the hold, let go as it is dropped or its process ends, or none
/// where another has it. The hold is the system's lock on a file
/// beside the done file, named for the session behind a dot, made
/// where none stands ([`hold_file`]) and never taken away, so a carry
/// killed part way leaves nothing to clear. Where another has it, it
/// is asked for again for `asked_for` before none is answered: a
/// moment for a carry ([`HELD_ASKED`]), which leaves the done file to
/// its holder, and longer for the node, whose session comes back by
/// nothing else. It keeps out only who asks for it: a carry or a node
/// of a build before this one asks for none.
///
/// # Errors
///
/// Where `session` is no name a file beside its done file could have,
/// the file can't be opened or locked or is no plain file, or it was
/// taken away and made anew each time it was asked for.
pub fn held(handover: &Path, session: &str, asked_for: Duration) -> io::Result<Option<fs::File>> {
    use std::os::unix::fs::MetadataExt as _;
    if !names_a_mark(session) {
        let why = "it is no name a file beside a done file could have";
        return Err(io::Error::new(io::ErrorKind::InvalidInput, why));
    }
    let path = handover.join(format!(".{session}{CARRY_HELD}"));
    let began = Instant::now();
    loop {
        let hold = hold_file(&path)?;
        match hold.try_lock() {
            Ok(()) => {
                // A hold on a file no longer at its name keeps nobody out.
                let (has, named) = (hold.metadata()?, fs::symlink_metadata(&path));
                if named.is_ok_and(|named| (named.dev(), named.ino()) == (has.dev(), has.ino())) {
                    return Ok(Some(hold));
                }
                if began.elapsed() >= asked_for {
                    let why = "the file it is held by was taken away each time it was asked for";
                    return Err(io::Error::other(why));
                }
            }
            Err(fs::TryLockError::WouldBlock) if began.elapsed() >= asked_for => return Ok(None),
            Err(fs::TryLockError::WouldBlock) => {}
            // The ask was only broken in on, so it is made again.
            Err(fs::TryLockError::Error(error)) if error.kind() == io::ErrorKind::Interrupted => {
                continue;
            }
            Err(fs::TryLockError::Error(error)) => return Err(error),
        }
        thread::sleep(HELD_EVERY);
    }
}

/// The process that holds a done file another has ([`held`]), as the
/// system's list of locks names it ([`holder`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holder {
    /// Its process's id, as the list says it.
    pub pid: u32,
    /// The name its program runs under, as the system says it of the
    /// process: its own word, which it may set. None where it can't
    /// be read, as of a process gone since.
    pub program: Option<String>,
}

impl Holder {
    /// How it is said in a log line: its id, and its program's name
    /// where one was read, escaped and cut, since the process chose
    /// it.
    #[must_use]
    pub fn said(&self) -> String {
        match &self.program {
            Some(program) => {
                let program = escaped_and_cut(program, STRAY_NAMED);
                format!("process {} ({program})", self.pid)
            }
            None => format!("process {}, whose program's name can't be read", self.pid),
        }
    }
}

/// How the system's list of locks says the kind of lock a done file
/// is held by ([`held`]).
const HELD_AS: &str = "FLOCK";

/// The process `locks`, the system's list of locks as Linux says it
/// in `/proc/locks`, names as holding the file at the device and
/// inode `stands` by the kind of lock a done file is held by
/// ([`HELD_AS`]): the first such, as only one can hold it. A line
/// reads `1: FLOCK  ADVISORY  WRITE 4242 fd:01:5767 0 EOF`, the
/// device's two numbers in hex; one that only waits for a lock has
/// `->` after its number and is passed over, as is one of another
/// kind, of another file, or that says no process or no place.
fn named_in(locks: &str, stands: (u32, u32, u64)) -> Option<u32> {
    locks.lines().find_map(|line| {
        let mut words = line.split_whitespace().skip(1);
        if words.next() != Some(HELD_AS) {
            return None;
        }
        // Past whether it is advised and what it bars.
        let process = words.nth(2)?.parse().ok()?;
        let mut place = words.next()?.split(':');
        let major = u32::from_str_radix(place.next()?, 16).ok()?;
        let minor = u32::from_str_radix(place.next()?, 16).ok()?;
        let inode = place.next()?.parse().ok()?;
        ((major, minor, inode) == stands).then_some(process)
    })
}

/// Who holds `session`'s done file in `handover` where another has
/// it ([`held`]), as the system's list of locks in `procs`, Linux's
/// `/proc` or a stand-in for it, names the process ([`named_in`]),
/// with the name its program runs under. The hold's file is looked
/// at through no link. None where the list can't be read, as on a
/// Mac, which has none, or names no holder: one in a process
/// namespace the reader can't see into is left out of the list, and
/// on a disk whose files say another device than its locks do none
/// matches.
///
/// What it gives: where a session is kept from coming back, the log
/// names the process that keeps it, so its reader knows what to end.
#[must_use]
pub fn holder(procs: &Path, handover: &Path, session: &str) -> Option<Holder> {
    if !names_a_mark(session) {
        return None;
    }
    // Read as the system types a device, which isn't one width on
    // every system this builds on.
    let hold = rustix::fs::lstat(handover.join(format!(".{session}{CARRY_HELD}"))).ok()?;
    let stands = (
        rustix::fs::major(hold.st_dev),
        rustix::fs::minor(hold.st_dev),
        hold.st_ino,
    );
    let locks = fs::read_to_string(procs.join("locks")).ok()?;
    let pid = named_in(&locks, stands)?;
    let program = fs::read_to_string(procs.join(pid.to_string()).join("comm"))
        .ok()
        .map(|name| name.trim_end().to_owned());
    Some(Holder { pid, program })
}

/// How the name of the mark beside a done file its session was
/// brought back from ends ([`mark_back`]).
pub const CARRY_BACK: &str = ".carry-back";

/// Marks `session`'s done file in `handover` as one its session was
/// brought back from: started again on `here`, this machine, after
/// its carry failed. A carry reads a done file no newer than the mark
/// as started from ([`read_done`]) while the mark is young
/// ([`BACK_OPENS_WITHIN`]), so none starts that session where it goes
/// as it opens here; one carried again writes its done file afresh,
/// newer than the mark. A start on another machine is marked
/// otherwise ([`mark_started`]), which says the session left.
///
/// # Errors
///
/// Where `session` is no name a file beside its done file could have,
/// or the mark can't be written.
pub fn mark_back(handover: &Path, session: &str, here: &str) -> Result<(), String> {
    if !names_a_mark(session) {
        return Err(format!(
            "{} is no name a file beside its done file could have",
            escaped_and_cut(session, STRAY_NAMED)
        ));
    }
    let said = format!("{session}\n{here}\n");
    laid_whole(handover, &format!("{session}{CARRY_BACK}"), said.as_bytes())
}

/// How long the mark a session was brought back by ([`mark_back`])
/// keeps its done file from a carry. The start that brought it back
/// may open nothing, refused by the harness or its program gone at
/// once, and nothing here sees which: a session that does open has
/// its done file set aside by the harness as its log opens, so one
/// that stands past this is taken as never opened from, and a carry
/// taken again starts it as any. That rests on the harness, which
/// nothing here reads: where it sets the done file aside later than
/// this, or never, as for a session left open and unasked, a carry
/// of all that rests starts the session where it goes though it
/// runs here, as every such carry did before the mark. Long beside a
/// program's start on a busy machine, and short beside how soon a
/// person takes a carry again.
pub const BACK_OPENS_WITHIN: Duration = Duration::from_secs(300);

/// Whether `mark` says the session of the done file at `done` was
/// brought back here from it and may be opening yet: a mark no older
/// than the file ([`marked`]), written within [`BACK_OPENS_WITHIN`]
/// of now, either way. One dated a little ahead counts, as a clock
/// set back since its writing leaves it; one dated further ahead
/// than that is no writing of this node's, and counted, it kept the
/// done file from every carry until its date (a reader's row of 9
/// December 2026).
fn back_marked(done: &Path, mark: &Path) -> bool {
    let young = |at: std::time::SystemTime| {
        let from_now = at.elapsed().unwrap_or_else(|ahead| ahead.duration());
        from_now < BACK_OPENS_WITHIN
    };
    marked(done, mark)
        && fs::metadata(mark)
            .and_then(|file| file.modified())
            .is_ok_and(young)
}

/// Writes `said` as the file `named` in `handover`, whole: aside,
/// under a name no session's file has, and renamed into place,
/// replacing what stood there. The handover is the sessions' to write
/// too, so whatever stands at the aside name, a link planted there
/// included, is taken away and the file made new rather than written
/// through it.
fn laid_whole(handover: &Path, named: &str, said: &[u8]) -> Result<(), String> {
    let aside = handover.join(format!(".{named}.part"));
    let _ = fs::remove_file(&aside);
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&aside)
        .and_then(|mut file| io::Write::write_all(&mut file, said))
        .and_then(|()| fs::rename(&aside, handover.join(named)))
        .map_err(|error| {
            let _ = fs::remove_file(&aside);
            format!("{}: {error}", handover.display())
        })
}

/// Whether the word a failed carry left in `handover` for `session`
/// ([`mark_failed`]) answers the done file that stands beside it:
/// names that file's `at`, as the harness holds it to. One left for
/// a done file since written afresh answers nothing.
#[must_use]
pub fn failed_answers(handover: &Path, session: &str) -> bool {
    if !names_a_mark(session) {
        return false;
    }
    let word = done_read(&handover.join(format!("{session}{CARRY_FAILED}")))
        .ok()
        .and_then(|read| serde_json::from_str::<Value>(&read).ok());
    let names = word.as_ref().and_then(|word| word["done"].as_str());
    names.is_some_and(|names| done_said_at(handover, session).is_ok_and(|at| at == names))
}

/// Whether a failed carry's word stands in `handover` for `session`
/// ([`mark_failed`]), whatever it says. A folder at its name is
/// none, since nothing reads one, nor is there one for a name no
/// file beside a done file could have.
#[must_use]
pub fn failed_stands(handover: &Path, session: &str) -> bool {
    names_a_mark(session)
        && fs::symlink_metadata(handover.join(format!("{session}{CARRY_FAILED}")))
            .is_ok_and(|found| !found.is_dir())
}

/// Says in `handover`, beside `session`'s done file, that the carry
/// that pushed that file, `carry` as this node keeps it, failed at
/// `step` before any start was asked on `to`, so nothing of it runs
/// there: whole, written aside under a name no session's file has and
/// renamed into place, replacing what an earlier failure left. It
/// names the done file it answers by `done`, that file's `at` as the
/// file writes it. The harness reads it where it would refuse the
/// session's log as carried away, and takes it only where `done` is
/// the `at` of the done file beside it, so one left for a file since
/// written afresh opens nothing; a carry takes away that of each done
/// file it holds ([`forget_failed`]). Until 8 December 2026 nothing told the
/// harness a carry had failed, so a session whose carry failed was
/// refused its own log for good.
///
/// # Errors
///
/// Where `session` is no name a file beside its done file could have,
/// its done file says no `at` to name, or the word can't be written.
pub fn mark_failed(
    handover: &Path,
    session: &str,
    (carry, to, step): (&str, &str, &str),
) -> Result<(), String> {
    if !names_a_mark(session) {
        return Err(format!(
            "{} is no name a file beside its done file could have",
            escaped_and_cut(session, STRAY_NAMED)
        ));
    }
    let done = done_said_at(handover, session)?;
    let said = serde_json::json!({
        "session": session, "carry": carry, "to": to, "step": step,
        "done": done, "at": jiff::Timestamp::now().to_string(),
    })
    .to_string();
    laid_whole(
        handover,
        &format!("{session}{CARRY_FAILED}"),
        said.as_bytes(),
    )
}

/// When `session`'s done file in `handover` says it was written, its
/// `at` as the file writes it, never read as a time: the harness holds
/// a word of a failed carry to that very string ([`mark_failed`]).
fn done_said_at(handover: &Path, session: &str) -> Result<String, String> {
    let path = handover.join(format!("{session}{DONE}"));
    let read = done_read(&path).map_err(|why| format!("{}: {why}", path.display()))?;
    let done = serde_json::from_str::<Value>(&read).unwrap_or(Value::Null);
    match done["at"].as_str() {
        Some(at) if done["session"] == session => Ok(at.to_owned()),
        _ => Err(format!(
            "{} says no time it was written for that session, so no word could answer it",
            path.display()
        )),
    }
}

/// Each session with a done file in `handover` that nothing has
/// started from ([`Handed`]), by id, in order: what a carry from here
/// pushes, the sessions it was told and those at rest alike, whenever
/// each file was written. None where the handover can't be read.
#[must_use]
pub fn unstarted_in(handover: &Path) -> Vec<String> {
    handed(handover)
        .map(|handed| handed.unstarted)
        .unwrap_or_default()
        .into_iter()
        .map(|(one, _)| one.session)
        .collect()
}

/// Each session a done file in `handover` says left since `since`
/// ([`left`]), by id, in order: those a carry begun then wrote, the
/// sessions it was told and what its push carried at rest alike. None
/// where the handover can't be listed.
#[must_use]
pub fn left_since(handover: &Path, since: jiff::Timestamp) -> Vec<String> {
    let mut gone: Vec<String> = fs::read_dir(handover)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let named = entry.file_name();
            let session = named.to_str()?.strip_suffix(DONE)?;
            (names_a_mark(session) && left(handover, session, since)).then(|| session.to_owned())
        })
        .collect();
    gone.sort();
    gone
}

/// Whether a mark can be named for `session` and hold it as its first
/// line: one name in a folder, with no control character.
fn names_a_mark(session: &str) -> bool {
    Path::new(session).file_name() == Some(OsStr::new(session)) && !controls(session)
}

/// Whether `line` holds a control character, a line's end among them,
/// so it would read as more or other than the one line it is to be.
fn controls(line: &str) -> bool {
    line.chars().any(char::is_control)
}

/// Puts what `brought` says of its session's cell in `handover`, beside
/// its done file, whole: written aside and renamed into place, so the
/// share never carries half of it, and replacing what an earlier carry
/// of the session put there rather than adding to it.
fn put_brought(handover: &Path, brought: &Brought) -> Result<(), String> {
    let session = brought.session.as_str();
    if Path::new(session).file_name() != Some(OsStr::new(session)) {
        return Err(format!("{session:?} can't name a file in the handover"));
    }
    let said = serde_json::to_vec(brought).map_err(|error| error.to_string())?;
    // Written before any session is told, so before the harness makes
    // the handover where this is the quest's first carry from here.
    fs::create_dir_all(handover).map_err(|error| format!("{}: {error}", handover.display()))?;
    let aside = handover.join(format!(".{session}{}.part", cell::FILE));
    // The handover is the sessions' to write too, so whatever stands at
    // the aside name, a link planted there included, is taken away and
    // the file made new rather than written through it.
    let _ = fs::remove_file(&aside);
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&aside)
        .and_then(|mut file| io::Write::write_all(&mut file, &said))
        .and_then(|()| fs::rename(&aside, handover.join(format!("{session}{}", cell::FILE))))
        .map_err(|error| {
            let _ = fs::remove_file(&aside);
            format!(
                "{session}'s cell wasn't put in {}: {error}",
                handover.display()
            )
        })
}

/// Takes away each cell in `handover` but those of `keeping` whose done
/// file is gone or started: an earlier carry's, which its session
/// refused or which finished. A cell beside a done file not yet started
/// is the one the carry that wrote that done file brought, as a failed
/// carry leaves it, so a carry taken again keeps it. Answers the sessions
/// whose cells it took away, by id.
fn forget_stale(handover: &Path, keeping: &BTreeSet<String>) -> Result<Vec<String>, String> {
    let entries = match fs::read_dir(handover) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", handover.display())),
    };
    let mut forgotten = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let named = path.file_name().and_then(OsStr::to_str).unwrap_or("");
        let Some(session) = named.strip_suffix(cell::FILE) else {
            continue;
        };
        // Only a file is a cell: anything else planted under its name is
        // passed over, so it can't stop every later carry.
        if keeping.contains(session) || entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let done = handover.join(format!("{session}{DONE}"));
        if done.exists() && !started_from(handover, &done, session) {
            continue;
        }
        match fs::remove_file(&path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(format!("{}: {error}", path.display()));
            }
            _ => forgotten.push(session.to_owned()),
        }
    }
    forgotten.sort();
    Ok(forgotten)
}

/// How the name of the mark beside a done file whose marked start
/// began no session ends ([`mark_unbegun`]).
pub const UNBEGUN: &str = ".unbegun";

/// Marks `session`'s done file in `handover` as one whose start on
/// `to` began no session there, which only that machine's node says.
/// A carry reads a done file whose start was marked no later than
/// this mark as not started from ([`started_from`]), so this
/// machine's node may bring its session back from it. The start's
/// own mark stays, so a carry taken later names its start otherwise
/// than the one that began nothing, and a start marked after this
/// says the session left again.
///
/// # Errors
///
/// Where `session` is no name a file beside its done file could
/// have, the start marked there names no machine or another than
/// `to`, since the word is of that one start alone, or the mark
/// can't be written.
pub fn mark_unbegun(handover: &Path, session: &str, to: &str) -> Result<(), String> {
    if !names_a_mark(session) {
        return Err(format!(
            "{} is no name a file beside its done file could have",
            escaped_and_cut(session, STRAY_NAMED)
        ));
    }
    match started_on(handover, session) {
        Some((Some(on), _)) if on == to => {}
        Some((on, _)) => {
            let on = on.map_or_else(
                || "no machine".to_owned(),
                |on| escaped_and_cut(&on, STRAY_NAMED),
            );
            return Err(format!(
                "the start marked beside its done file names {on}, so that it began \
                 nothing on {to} says nothing of it"
            ));
        }
        None => return Err("no start is marked beside its done file".to_owned()),
    }
    let said = format!("{session}\n{to}\n");
    laid_whole(handover, &format!("{session}{UNBEGUN}"), said.as_bytes())
}

/// Whether the done file at `done`, `session`'s in `handover`, was
/// started from: its start is marked ([`marked`]), and no mark as
/// young as that one says the start began no session
/// ([`mark_unbegun`]).
fn started_from(handover: &Path, done: &Path, session: &str) -> bool {
    let mark = handover.join(format!("{session}{STARTED}"));
    let unbegun = handover.join(format!("{session}{UNBEGUN}"));
    marked(done, &mark) && !marked(&mark, &unbegun)
}

/// Whether `mark` says the done file at `done` started: a mark no older
/// than it, since a session carried again writes its done file afresh.
fn marked(done: &Path, mark: &Path) -> bool {
    let modified = |path: &Path| fs::metadata(path).and_then(|file| file.modified()).ok();
    match (modified(done), modified(mark)) {
        (Some(done), Some(mark)) => mark >= done,
        _ => false,
    }
}

/// A hostname up to its first dot, as the harness names a machine's
/// handover: a Mac calls itself `lantern.local`, and its handover goes in
/// `lantern`.
pub(crate) fn short_host(host: &str) -> &str {
    host.split('.')
        .next()
        .filter(|short| !short.is_empty())
        .unwrap_or(host)
}

/// Why `pi-carry` failed: what its `{"kind": "failed", "why"}` lines said
/// on its output, since it says everything there, else what it wrote to
/// its errors, else how it `ended` and the last line it printed, so a
/// failure is never said with no why. Whichever it quotes goes through
/// [`escaped_and_cut`], since the node's log is where it goes.
fn failed_why(output: &[u8], errors: &[u8], ended: ExitStatus) -> String {
    let output = String::from_utf8_lossy(output);
    let said: Vec<String> = output
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|line| line["kind"] == "failed")
        .filter_map(|line| line["why"].as_str().map(str::to_owned))
        .collect();
    if !said.is_empty() {
        // Joined as they came and escaped whole, which escapes each line
        // alike, since "; " holds nothing to escape.
        return escaped_and_cut(&said.join("; "), WHY_SAID);
    }
    let errors = String::from_utf8_lossy(errors);
    let errors = errors.trim();
    if !errors.is_empty() {
        return escaped_and_cut_between(errors, ERRORS_SAID);
    }
    let how = how_ended(ended);
    match output.lines().map(str::trim).rfind(|line| !line.is_empty()) {
        Some(last) => format!(
            "{how}, saying nothing of why; its last line was {}",
            escaped_and_cut(last, LAST_SAID)
        ),
        None => format!("{how}, saying nothing"),
    }
}

/// How `pi-carry` `ended`, where it failed: the code it exited with,
/// or the signal that ended it.
fn how_ended(ended: ExitStatus) -> String {
    match (ended.code(), ended.signal()) {
        (Some(code), _) => format!("it exited {code}"),
        (None, Some(signal)) => format!("it was ended by signal {signal}"),
        (None, None) => "it ended".to_owned(),
    }
}

/// The file in a carry's handover that keeps all `pi-carry` said the
/// last time it failed there ([`rest_failed`]). No session's file is
/// named so, and it ends as no done file, cell or mark does.
const REST_SAID: &str = "pi-carry.failed.txt";

/// What a carry says once `pi-carry` failed: why, as [`failed_why`]
/// cuts it, then the file in `handover` that keeps all it printed and
/// all its errors, whole. The cut sentence is all that reaches the
/// node's log, a finding or the carry's kept line: of seven refusals
/// one carry's `pi-carry` gave, one and a half could be read after
/// (8 December 2026). What it gives: whoever reads why a carry
/// failed can read all of it. The file is laid whole
/// ([`laid_whole`]) and replaced by the next failure in that
/// handover, so it never grows. Where it can't be kept the sentence
/// says so and why, and the carry fails as it would have. What it
/// keeps is as `pi-carry` wrote it, a session's words among it,
/// unescaped: it is a file in the handover, which is the sessions'
/// to write too, and no line of a log.
fn rest_failed(handover: &Path, output: &[u8], errors: &[u8], ended: ExitStatus) -> String {
    let why = failed_why(output, errors, ended);
    let mut said = format!("{PI_CARRY}: {}.\nAll it printed:\n", how_ended(ended)).into_bytes();
    said.extend_from_slice(output);
    said.extend_from_slice(b"\nAll its errors:\n");
    said.extend_from_slice(errors);
    match laid_whole(handover, REST_SAID, &said) {
        Ok(()) => format!(
            "{PI_CARRY} failed: {why}; all it said is kept in {}",
            handover.join(REST_SAID).display()
        ),
        Err(error) => format!("{PI_CARRY} failed: {why}; all it said couldn't be kept: {error}"),
    }
}

/// The most done files a carry says start nothing ([`Stray`]): the
/// handover is the sessions' to write too, so one filling it with
/// strays fills no log.
const STRAYS_SAID: usize = 16;

/// The most of a stray done file's name, and of the session it says,
/// that is quoted: a session's id is a few dozen characters.
const STRAY_NAMED: usize = 120;

/// The most of `pi-carry`'s last line [`failed_why`] quotes: enough for
/// one of its JSON lines, short of one swamping the node's log.
const LAST_SAID: usize = 200;

/// The most of `pi-carry`'s failed lines, joined, that [`failed_why`]
/// quotes: a why is one of its sentences, and a carry held back by a
/// few trees says one for each, so room for three of [`LAST_SAID`]'s
/// size, short of a run of them swamping the node's log.
const WHY_SAID: usize = 600;

/// The most of `pi-carry`'s errors [`failed_why`] quotes: more than one
/// line's worth, since what fails before it can say why, a shell or the
/// runtime under it, says so over several lines with the cause rarely
/// in the first, yet short of a whole trace swamping the node's log.
/// Cut from the middle ([`escaped_and_cut_between`]), as a trace's
/// cause is most often at its end.
const ERRORS_SAID: usize = 1000;

/// `text`, something `pi-carry` said, as [`failed_why`] quotes it: its
/// control characters escaped, its newlines among them, so it can't pass
/// as the node's own words or break the log's one line, and its
/// backslashes doubled, so its words can't show an escape, then cut to
/// `most` characters, so it can't swamp the log. Escaped before it is
/// cut, so the cut counts what the log is given, and cut between whole
/// escapes, so a character whose escape the cut would split is left out
/// whole rather than leaving part of it, which could read as another.
fn escaped_and_cut(text: &str, most: usize) -> String {
    let (each, whole) = fitting(text.chars(), most);
    if whole {
        each.concat()
    } else {
        format!("{}...", each.concat())
    }
}

/// `text` as [`escaped_and_cut`] quotes it, but cut from its middle: the
/// first half of `most` characters and the last, with `...` between, so
/// a trace keeps what was running as it began and the cause it ends on.
pub(super) fn escaped_and_cut_between(text: &str, most: usize) -> String {
    let (each, whole) = fitting(text.chars(), most);
    if whole {
        return each.concat();
    }
    let head = fitting(text.chars(), most / 2).0.concat();
    let mut tail = fitting(text.chars().rev(), most - most / 2).0;
    tail.reverse();
    format!("{head}...{}", tail.concat())
}

/// One character `pi-carry` said as it is escaped for the log, so a cut
/// can fall only between them.
fn escaped(said: char) -> String {
    if said == '\\' {
        r"\\".to_owned()
    } else {
        crate::declared::controls_escaped(said.encode_utf8(&mut [0; 4]))
    }
}

/// As many of `chars`, in the order given, as fit in `most` characters
/// once [`escaped`], and whether that was all of them. Escaped one at a
/// time and only as far as the cut, so however much `pi-carry` said, a
/// quote of it costs no more than `most`.
fn fitting(chars: impl Iterator<Item = char>, most: usize) -> (Vec<String>, bool) {
    let mut room = most;
    let mut each = Vec::new();
    for said in chars {
        let one = escaped(said);
        let count = one.chars().count();
        if count > room {
            return (each, false);
        }
        room -= count;
        each.push(one);
    }
    (each, true)
}

/// Whether the node's `answer` to `"Takes"` finds the starts taken: only
/// a placement on a machine does. A node too old to know the ask refuses
/// it as no request, which says nothing of the machine the carry goes to.
fn untaken(answer: Reply) -> Result<(), Untaken> {
    match answer {
        Ok(Response::Placement(Placement::Placed { .. })) => Ok(()),
        Err(why) if why.starts_with("not a request") && why.contains("`Takes`") => {
            Err(Untaken::Unasked(
                "it runs a mycelium too old to know the ask, so restart it on the new build \
                 and carry again"
                    .to_owned(),
            ))
        }
        Err(why) => Err(Untaken::Refused(why)),
        Ok(other) => Err(Untaken::Unasked(format!(
            "it answered {other:?} for whether a start is taken"
        ))),
    }
}

#[cfg(test)]
mod tests {
    mod unanswered;
    use std::collections::BTreeSet;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::process::ExitStatusExt;
    use std::path::Path;
    use std::process::ExitStatus;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, SystemTime};

    use serde_json::{Value, json};

    use super::{
        ERRORS_SAID, LAST_SAID, UNREADABLE_REFUSAL, Unreadable, WHY_SAID, escaped_and_cut,
        escaped_and_cut_between, failed_why, forget_stale, handover, left, mark_started,
        put_brought, refusals, refused, rest_failed, short_host, unstarted, untaken,
    };
    use crate::carry::cell::Brought;
    use crate::carry::{Refused, Untaken, ground, held_there};
    use crate::guarded::Guarded;
    use crate::placement::Placement;
    use crate::share::tree::content;
    use crate::wire::{Request, Response, Taking};

    #[test]
    fn only_a_placement_on_a_machine_finds_starts_taken() {
        let placed = Placement::Placed {
            machine: "tern".to_owned(),
            passed: Vec::new(),
        };
        assert_eq!(untaken(Ok(Response::Placement(placed))), Ok(()));
        assert!(
            matches!(
                untaken(Ok(Response::Placement(Placement::Pending {
                    misses: Vec::new()
                }))),
                Err(Untaken::Unasked(_))
            ),
            "a placement nowhere isn't taken"
        );
        assert_eq!(
            untaken(Err("nowhere: tern is a Mac".to_owned())),
            Err(Untaken::Refused("nowhere: tern is a Mac".to_owned())),
            "a refusal is the machine's, as said"
        );
    }

    // KP0L6A's 45a01eb2, 6 December 2026: an unattended room's node
    // refuses the tell and the takes its own link's end puts to it for
    // a carry the person ordered at home, so the end is to say which
    // of them a link proved, and a node may then tell them apart.
    #[test]
    fn hands_say_a_link_proved_their_tell_and_their_takes_only_where_made_so() {
        use super::{Hands, Places, Through};
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let asked = Arc::new(Mutex::new(Vec::new()));
        let hands = || {
            let heard = Arc::clone(&asked);
            let socket = dir.path().join("work.sock");
            let within = Duration::from_secs(1);
            Through::new(socket, places.clone(), "QEST-20261115-HARBOR", within).asking(Box::new(
                move |request| {
                    heard.lock().expect("unpoisoned").push(request.clone());
                    Err("refused".to_owned())
                },
            ))
        };
        let said = |mut hands: Through, built: bool| {
            let _ = hands.steer("harbor", json!({"act": "carry", "from": "person"}));
            let _ = hands.takes(&Taking {
                proven: built,
                ..Taking::of(Vec::new())
            });
            let asked = std::mem::take(&mut *asked.lock().expect("unpoisoned"));
            let proven = |request| match request {
                Request::Steer { proven, .. } => ("Steer", proven),
                Request::Takes(Taking { proven, .. }) => ("Takes", proven),
                other => panic!("asked {other:?}"),
            };
            asked.into_iter().map(proven).collect::<Vec<_>>()
        };
        assert_eq!(
            said(hands().proven(), false),
            [("Steer", true), ("Takes", true)],
            "hands a link's end made so say it of both"
        );
        assert_eq!(
            said(hands(), true),
            [("Steer", false), ("Takes", false)],
            "the person's own and a node's say it of neither, whatever a step built"
        );
        // This build passes over a word it doesn't know on either
        // ask, which is how a node built before the word reads one
        // that says it.
        for later in [
            r#"{"Steer":{"address":"harbor","steer":{},"a-later-word":true}}"#,
            r#"{"Takes":{"starts":[],"a-later-word":true}}"#,
        ] {
            let read = serde_json::from_str::<Request>(later);
            assert!(read.is_ok(), "a word unknown here is passed over: {read:?}");
        }
    }

    /// A node on `socket` as a carry asks one, answering from a thread
    /// of its own for as long as the tests run: it names skiff and
    /// wren as its machines and no session, and refuses each `Takes`,
    /// passing on whether it said a link proved it.
    fn carrying_node(socket: &Path) -> std::sync::mpsc::Receiver<bool> {
        use std::io::{BufRead, BufReader, Write};

        use crate::facts;
        let listener = std::os::unix::net::UnixListener::bind(socket).expect("the node listens");
        let (asked, heard) = std::sync::mpsc::channel();
        let machines: Vec<_> = ["skiff", "wren"]
            .iter()
            .map(|name| facts::measure(name, &facts::Sources::nowhere()))
            .collect();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { return };
                let mut line = String::new();
                if BufReader::new(&stream).read_line(&mut line).is_err() {
                    continue;
                }
                let reply: crate::wire::Reply = match serde_json::from_str(&line) {
                    Ok(Request::Machines) => Ok(Response::Machines(machines.clone())),
                    Ok(Request::Sessions) => Ok(Response::Sessions(Vec::new())),
                    Ok(Request::Takes(taking)) => {
                        let _ = asked.send(taking.proven);
                        Err("it takes none now".to_owned())
                    }
                    other => Err(format!("asked {other:?}")),
                };
                let mut said = serde_json::to_vec(&reply).expect("a reply");
                said.push(b'\n');
                let _ = stream.write_all(&said);
            }
        });
        heard
    }

    // The same ruling: a carry the person asks on their own machine,
    // or its node makes for them, is as it was, and a link's end says
    // the word only of a carry it vouched for.
    #[test]
    fn a_carry_says_a_link_proved_its_takes_only_as_a_links_end_that_vouched() {
        use super::{Places, for_a_link, for_the_person};
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let socket = dir.path().join("node").join("work.sock");
        fs::create_dir_all(dir.path().join("node")).expect("its folder");
        let heard = carrying_node(&socket);
        let names = ("QEST-20261115-HARBOR", "skiff", "wren");
        let said = |carried: Result<Value, String>| {
            let why = carried.expect_err("the node refuses its takes");
            assert!(
                why.ends_with("it takes none now"),
                "it reached the node: {why}"
            );
            heard.try_iter().collect::<Vec<_>>()
        };
        assert_eq!(
            said(for_a_link(
                socket.clone(),
                places.clone(),
                names,
                (true, Guarded::of(&[]))
            )),
            [true],
            "a link's end that vouched for the carry says so"
        );
        assert_eq!(
            said(for_a_link(
                socket.clone(),
                places.clone(),
                names,
                (false, Guarded::of(&[]))
            )),
            [false],
            "one that didn't says nothing of it"
        );
        assert_eq!(
            said(for_the_person(socket, places, names, Guarded::of(&[]))),
            [false],
            "and the person's own carry is as it was"
        );
    }

    /// HARBOR's session as a carry is told it, and hands of a carry
    /// of its quest whose node answers no ask, each ask kept: its
    /// handover is made, with the done file the session left there
    /// holding `text` beside its id.
    fn hands_with_one_left(
        places: super::Places,
        text: &str,
    ) -> (
        super::Through,
        crate::record::Session,
        Arc<Mutex<Vec<String>>>,
    ) {
        let quest = "QEST-20261115-HARBOR";
        let asked = Arc::new(Mutex::new(Vec::new()));
        let heard = asked.clone();
        let socket = places.state.join("work.sock");
        let hands = super::Through::new(socket, places, quest, Duration::from_secs(5)).asking(
            Box::new(move |request| {
                heard.lock().expect("kept").push(format!("{request:?}"));
                Err("this test's node answers nothing".to_owned())
            }),
        );
        fs::create_dir_all(&hands.handover).expect("its handover");
        let at = jiff::Timestamp::now().to_string();
        let done = json!({"session": "s-harbor", "at": at, "text": text});
        let file = hands.handover.join("s-harbor.done.json");
        fs::write(file, done.to_string()).expect("it left");
        let session = serde_json::from_value(json!({
            "id": "r-HARBOR", "address": "HARBOR", "machine": "skiff", "groups": [],
            "state": "busy", "quest": quest, "at": "2026-11-07T21:00:00Z",
            "presence": {"session": "s-harbor"},
        }));
        (hands, session.expect("a session"), asked)
    }

    /// Carries on HARBOR's `session`, told, to `to` by `hands`, as
    /// the person's, and answers the step it failed at and why.
    fn carried_on_to(
        hands: &mut super::Through,
        session: &crate::record::Session,
        to: &str,
    ) -> Option<(String, String)> {
        let mut failed = None;
        let carried = crate::carry::carry_told(
            hands,
            ("QEST-20261115-HARBOR", "skiff", to),
            (std::slice::from_ref(session), false),
            &crate::carry::Ordered::by_the_person(),
            &mut |line: &Value| failed = crate::carry::failed_at(line).or(failed.take()),
        );
        carried.is_err().then_some(failed).flatten()
    }

    /// Places under `dir`, as a carry's hands are given them.
    fn places_under(dir: &Path) -> super::Places {
        super::Places {
            quests: dir.join("quests"),
            scratch: dir.join("scratch"),
            home: dir.join("home"),
            state: dir.join("state"),
        }
    }

    // The crossing cell's terms (bbc24ee3, 10 December 2026) for the
    // mark of where a carry goes: a worker is sent a carry's files
    // only where the carry is marked as going to it, so a carry that
    // went on with no mark would wait for files never sent. One that
    // can't make the mark fails at its share step, saying that the
    // sessions wait here, and asks its node nothing of the share, so
    // nothing is given.
    #[test]
    fn a_carry_that_cant_mark_where_it_goes_fails_its_share_and_asks_its_node_nothing() {
        let dir = tempfile::tempdir().expect("places");
        let (mut hands, session, asked) = hands_with_one_left(places_under(dir.path()), "once");
        // A folder where the mark goes: no file is renamed over one.
        let mark = hands.handover.join("s-harbor.going");
        fs::create_dir(&mark).expect("in the mark's way");
        let (step, why) = carried_on_to(&mut hands, &session, "tern").expect("the carry fails");
        assert_eq!(step, "share", "at its share step: {why}");
        assert!(
            why.contains("no mark could be made that this carry goes there")
                && why.contains("waits in the handover here"),
            "saying what stopped it and where the session's work is: {why}"
        );
        assert_eq!(
            *asked.lock().expect("kept"),
            Vec::<String>::new(),
            "its node is asked nothing of the share, so nothing is given"
        );
        assert!(
            mark.is_dir() && !hands.handover.join(".s-harbor.going.part").exists(),
            "and nothing is left where the mark was being written"
        );
    }

    // The same terms: a carry that failed and is made again to
    // another room marks its done file for the room it goes to then,
    // and a session carried again, its done file written anew, is
    // marked by that file's hash, so the earlier mark stands for
    // neither.
    #[test]
    fn a_carry_made_again_marks_its_done_file_for_the_worker_machine_it_goes_to_then() {
        let dir = tempfile::tempdir().expect("places");
        let marked = |hands: &super::Through| {
            let done = fs::read(hands.handover.join("s-harbor.done.json")).expect("its done file");
            let mark = fs::read_to_string(hands.handover.join("s-harbor.going")).ok();
            (mark, content(&done).hash)
        };
        let (mut hands, session, _) = hands_with_one_left(places_under(dir.path()), "once");
        let failed = carried_on_to(&mut hands, &session, "tern");
        let (mark, first) = marked(&hands);
        assert_eq!(
            mark,
            Some(format!("s-harbor\ntern\n{first}\n")),
            "marked as going to tern before its node is asked to share: {failed:?}"
        );
        drop(hands);

        let (mut hands, session, _) = hands_with_one_left(places_under(dir.path()), "again");
        let failed = carried_on_to(&mut hands, &session, "gull");
        let (mark, second) = marked(&hands);
        assert_ne!(first, second, "the done file written anew is another");
        assert_eq!(
            mark,
            Some(format!("s-harbor\ngull\n{second}\n")),
            "made again to gull, the mark names gull and the done file as it stands: {failed:?}"
        );
    }

    // The crossing cell's term (bbc24ee3, 10 December 2026): the
    // mark of where a carry goes lies beside the done files a carry
    // reads, and a carry reads there only names that end as a done
    // file's does, so the mark is neither started from nor said as
    // a done file nothing starts from.
    #[test]
    fn a_mark_of_where_a_carry_goes_is_no_done_file_and_no_stray_to_a_carry() {
        let dir = tempfile::tempdir().expect("a handover");
        let done = json!({"session": "s-one", "trees": []});
        fs::write(dir.path().join("s-one.done.json"), done.to_string()).expect("a done file");
        fs::write(dir.path().join("s-one.going"), "s-one\ntern\nits-hash\n").expect("a mark");
        let read = super::handed(dir.path()).expect("the handover is read");
        let sessions: Vec<&str> = read
            .unstarted
            .iter()
            .map(|(one, _)| one.session.as_str())
            .collect();
        assert_eq!(
            (sessions, read.strays.len()),
            (vec!["s-one"], 0),
            "the done file beside the mark is started from, and the mark is no stray"
        );
    }

    #[test]
    fn a_node_too_old_to_know_the_ask_is_said_as_this_machines() {
        // A node from before the ask reads requests as this one, with no
        // `Takes` among them, and refuses as it refuses any line.
        #[derive(Debug, serde::Deserialize)]
        enum Old {
            Start,
            Run,
        }
        let line = serde_json::to_string(&Request::Takes(Taking::of(Vec::new()))).expect("a line");
        let error = serde_json::from_str::<Old>(&line).expect_err("unknown to it");
        let old = format!("not a request: {error}");
        let Err(Untaken::Unasked(why)) = untaken(Err(old)) else {
            panic!("an older node's refusal is no refusal of the machine");
        };
        assert!(why.contains("too old"), "saying why: {why}");
    }

    /// Writes `session`'s done file in `handover`, as the harness does.
    fn write_done(handover: &Path, session: &str) {
        fs::write(
            handover.join(format!("{session}.done.json")),
            format!("{{\"session\": \"{session}\", \"trees\": []}}"),
        )
        .expect("a done file");
    }

    /// The sessions of the done files in `handover` not yet started.
    fn sessions(handover: &Path) -> Vec<String> {
        unstarted(handover)
            .expect("read")
            .into_iter()
            .map(|(one, _)| one.session)
            .collect()
    }

    #[test]
    fn a_done_file_marked_started_is_carried_no_more_but_stays_for_its_arrival() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        write_done(handover, "s-first");
        write_done(handover, "s-second");
        assert_eq!(sessions(handover), ["s-first", "s-second"], "both carried");
        mark_started(handover, "s-first", "tern", None).expect("marked");
        assert_eq!(
            sessions(handover),
            ["s-second"],
            "the one started goes no more"
        );
        assert!(
            handover.join("s-first.done.json").exists(),
            "its done file stays where the other machine reads it"
        );
    }

    // A handover keeps every carry made through it, and the share is to
    // read a start's mark to tell which of them arrived, and where: so
    // the mark is of the done file as the carry read it, whatever stands
    // at its name once the start has answered.
    #[test]
    fn a_starts_mark_names_the_machine_and_the_done_file_the_carry_read() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let said = || fs::read_to_string(handover.join("s-first.started")).expect("a mark");
        write_done(handover, "s-first");
        let done = handover.join("s-first.done.json");
        let read = content(&fs::read(&done).expect("a done file")).hash;
        let carried = unstarted(handover).expect("read");
        assert_eq!(carried.len(), 1, "one session is carried");
        let from = Some(carried[0].1.as_str());
        fs::write(&done, "{\"session\": \"s-first\", \"trees\": [\"since\"]}")
            .expect("written afresh while its start is out");
        mark_started(handover, "s-first", "tern", from).expect("marked");
        assert_eq!(
            said(),
            format!("s-first\ntern\n{read}\n"),
            "a line each: the session, where it started, the carry it started from"
        );

        // A name that is no plain line is left out, and what the mark is
        // of with it, as is a done file these hands never read: the
        // start is marked all the same.
        for odd in ["", " tern", "tern ", "te\nrn"] {
            mark_started(handover, "s-first", odd, from).expect("marked all the same");
            assert_eq!(said(), "s-first\n", "{odd:?} names no machine");
        }
        mark_started(handover, "s-first", "tern", None).expect("marked all the same");
        assert_eq!(
            said(),
            "s-first\n",
            "of no done file read, the session alone"
        );
        assert!(sessions(handover).is_empty(), "and it is carried no more");
    }

    // 259FDF08's b71a7cd9 (1), from council 000066: a session whose id
    // holds a control character started and was then refused its mark,
    // so the next carry started it again.
    #[test]
    fn a_done_file_whose_session_no_mark_is_named_for_starts_nothing() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        write_done(handover, "s-first");
        fs::write(
            handover.join("s\u{1b}odd.done.json"),
            "{\"session\": \"s\\u001bodd\", \"trees\": []}",
        )
        .expect("a done file");
        assert_eq!(
            sessions(handover),
            ["s-first"],
            "it is passed over, and what is beside it is carried"
        );
    }

    // The mark is named for the session a done file says, and looked
    // for at the name the done file is filed under: where the two
    // differ no mark ever stood for it, so every carry started it.
    #[test]
    fn a_done_file_filed_under_another_sessions_name_starts_nothing() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        write_done(handover, "s-first");
        fs::write(
            handover.join("s-filed.done.json"),
            "{\"session\": \"s-said\", \"trees\": []}",
        )
        .expect("a done file");
        assert_eq!(
            sessions(handover),
            ["s-first"],
            "it is passed over, and what is beside it is carried"
        );
    }

    /// Whether `places` marks `quest`'s handover as taken from `from`
    /// for a carry asked back.
    fn marked_home(places: &super::Places, from: &str, quest: &str) -> bool {
        places.takes_home(from, quest)
    }

    // Council 000113: marking named the quest's handover here for
    // sharing with no look through it, where a carry made from here
    // and a seat given both look first, so a file named as a secret
    // in it was sent to each worker given the quest to write.
    #[test]
    fn a_carry_asked_back_names_no_handover_that_holds_a_file_named_as_a_secret() {
        use super::Places;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261208-SECRET";
        fs::create_dir_all(places.record(quest)).expect("its record");
        places.offer(quest, &[]).expect("shared here");
        let secret = places
            .scratch
            .join(quest)
            .join("handover/skiff/github-token");
        fs::create_dir_all(secret.parent().expect("a folder")).expect("a handover");
        fs::write(&secret, "no token at all").expect("a file");
        let named = || {
            let ledger = places.ledgers().read(quest).expect("its ledger read");
            ledger.scratch.contains("handover")
        };
        let marked = || marked_home(&places, "tern", quest);

        let refused = super::takes_home(&places, (quest, "tern"), None, &Guarded::of(&[]))
            .expect_err("no carry back is asked over such a handover");
        assert!(
            refused.contains("github-token") && refused.contains("names a secret"),
            "the refusal names the file and why: {refused}"
        );
        assert!(
            refused.contains("None was told to carry"),
            "and that no session was told: {refused}"
        );
        assert!(
            !named() && !marked(),
            "the handover is neither named for sharing nor marked as taken"
        );
        fs::remove_file(&secret).expect("the file taken out");
        let asked = super::takes_home(&places, (quest, "tern"), None, &Guarded::of(&[]));
        assert!(
            asked.is_ok(),
            "asked again once it is out, the carry goes on: {asked:?}"
        );
        assert!(
            named() && marked(),
            "with the handover named and marked as taken from tern"
        );
    }

    // Council 000115: the look fails shut. A handover that can't be
    // looked through is named for no sharing, and its carry back is
    // asked of nobody.
    #[test]
    fn a_carry_asked_back_names_no_handover_it_cant_look_through() {
        use super::Places;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261208-UNSEEN";
        fs::create_dir_all(places.record(quest)).expect("its record");
        places.offer(quest, &[]).expect("shared here");
        // Deeper than the look goes.
        let mut deep = places.scratch.join(quest).join("handover");
        for _ in 0..20 {
            deep.push("deeper");
        }
        fs::create_dir_all(&deep).expect("a deep handover");
        let refused = super::takes_home(&places, (quest, "tern"), None, &Guarded::of(&[]))
            .expect_err("no carry back is asked over a handover not looked through");
        assert!(
            refused.contains("can't be told free of secrets")
                && refused.contains("None was told to carry"),
            "the refusal says why, and that none was told: {refused}"
        );
        let ledger = places.ledgers().read(quest).expect("its ledger read");
        assert!(
            !ledger.scratch.contains("handover") && !marked_home(&places, "tern", quest),
            "the handover is neither named for sharing nor marked as taken"
        );
    }

    // A mark that can't be made: for a machine the record holds as
    // a worker the carry is refused before anything is asked, and
    // for any other it is only said.
    #[test]
    fn a_mark_that_cant_be_made_refuses_a_worker_and_is_only_said_of_another() {
        use super::Places;
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261208-UNMARK";
        // A file where the folder of such marks would be made.
        fs::create_dir_all(&places.state).expect("its state");
        fs::write(places.state.join("siblings"), "no folder").expect("a file");
        let room = facts::Machine {
            worker: true,
            held_for: facts::HeldFor::Agents,
            ..facts::measure("tern", &facts::Sources::nowhere())
        };
        let lasting = facts::measure("tern", &facts::Sources::nowhere());

        let refused = super::takes_home(&places, (quest, "tern"), Some(&room), &Guarded::of(&[]))
            .expect_err("a worker isn't asked where nothing is marked");
        assert!(
            refused.contains("isn't asked back from tern")
                && refused.contains("None was told to carry"),
            "the refusal says none was told: {refused}"
        );
        let before = crate::lines::said().len();
        for there in [Some(&lasting), None] {
            let asked = super::takes_home(&places, (quest, "tern"), there, &Guarded::of(&[]));
            assert!(
                asked.is_ok(),
                "a machine the record holds as no worker, or not at all, is asked all \
                 the same: {asked:?}"
            );
        }
        let said = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains(quest) && line.contains("isn't marked as taken"))
            .count();
        assert_eq!(
            said, 2,
            "and the log says each time that nothing was marked"
        );
    }

    /// Keeps what a carry back about to be asked of `from` lists of
    /// `quest` beside its mark in `places`, as the node does, `there`
    /// being what its record holds of `from`.
    fn listing_kept(
        places: &super::Places,
        (quest, from): (&str, &str),
        there: Option<&crate::facts::Machine>,
    ) -> Result<Option<u64>, String> {
        let listed = BTreeSet::from([quest.to_owned()]);
        super::keeps_asked_back(places, (quest, from), &listed, there, &Guarded::of(&[]))
    }

    // Council 000117: a listing that couldn't be kept was only said
    // in the log and the carry asked all the same, where the same
    // fault refuses each arrival: its sessions would be told, end
    // there and start nowhere. For a machine the record holds as a
    // worker the carry is refused before anything is asked, and for
    // any other it is only said.
    #[test]
    fn a_listing_that_cant_be_kept_refuses_a_worker_and_is_only_said_of_another() {
        use super::Places;
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261208-UNKEPT";
        places
            .take_home_for_a_carry("tern", quest)
            .expect("marked as taken from tern");
        // A folder where the listing would be kept.
        let marks = places.state.join("siblings").join("tern").join(quest);
        fs::create_dir_all(marks.join("asked-back.json")).expect("a folder in its place");
        let machine = facts::Machine {
            worker: true,
            held_for: facts::HeldFor::Agents,
            ..facts::measure("tern", &facts::Sources::nowhere())
        };

        let refused = listing_kept(&places, (quest, "tern"), Some(&machine))
            .expect_err("a worker isn't asked where what the ask lists can't be kept");
        assert!(
            refused.contains("isn't asked back from tern")
                && refused.contains("None was told to carry"),
            "the refusal says none was told: {refused}"
        );
        let before = crate::lines::said().len();
        let asked = listing_kept(&places, (quest, "tern"), None);
        assert_eq!(
            asked,
            Ok(None),
            "a machine the record doesn't hold is asked all the same"
        );
        let said = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains(quest) && line.contains("isn't kept beside its mark"))
            .count();
        assert_eq!(said, 1, "and the log says that nothing was kept");
    }

    // Council 000069: refused as the handover was read, such a file
    // failed the carry's push after its sessions were told, so they
    // ended here and none started there. It is passed over instead,
    // and said once a carry, which looks at its handover every while.
    #[test]
    fn a_done_file_no_mark_fits_is_said_once_a_carry_and_holds_no_other() {
        use super::{Hands, Places, Through};
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261205-STRAYS";
        let host = rustix::system::uname()
            .nodename()
            .to_string_lossy()
            .into_owned();
        let at = handover(&places.scratch, quest, &host);
        fs::create_dir_all(&at).expect("a handover");
        write_done(&at, "s-first");
        fs::write(
            at.join("s-strayed.done.json"),
            "{\"session\": \"s-said\", \"trees\": []}",
        )
        .expect("a done file");
        fs::write(at.join("s\u{1b}stray.done.json"), "no done file at all").expect("a file");
        let mut hands = Through::new(
            dir.path().join("work.sock"),
            places,
            quest,
            Duration::from_secs(1),
        );
        let before = crate::lines::said().len();
        for look in ["first", "second"] {
            let done = hands.done().expect("the handover is read");
            let carried: Vec<&str> = done.iter().map(|one| one.session.as_str()).collect();
            assert_eq!(carried, ["s-first"], "at the {look} look");
        }
        let said: Vec<String> = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains(quest))
            .cloned()
            .collect();
        let of = |name: &str| said.iter().filter(|line| line.contains(name)).count();
        assert_eq!(
            of("s-strayed.done.json"),
            1,
            "the one misfiled is said once: {said:?}"
        );
        assert!(
            said.iter().any(|line| line.contains("s-said")),
            "with the session it says: {said:?}"
        );
        assert_eq!(
            of("s\\u{1b}stray.done.json"),
            1,
            "the one misnamed is said once, escaped: {said:?}"
        );
        assert!(
            said.iter().all(|line| !line.contains('\u{1b}')),
            "and never as it is: {said:?}"
        );
    }

    // Left by that mend: a done file that holds no carry's JSON, or
    // can't be read as a file, still failed the handover's reading, so
    // one such file, which anything writing in a handover can leave
    // there, failed every carry through it after its sessions were
    // told. It is passed over as one no mark fits is, and said once a
    // carry with why. Council 000083: nothing held either why, a link
    // at a done file's name was read through, one of any length was
    // read whole, and one whose why changed was said again.
    #[test]
    fn a_done_file_that_cant_be_read_is_said_once_a_carry_and_holds_no_other() {
        use super::Hands;
        let quest = "QEST-20261205-UNREAD";
        let (dir, at, mut hands) = hands_at(quest);
        let named = |session: &str| at.join(format!("{session}.done.json"));
        write_done(&at, "s-first");
        fs::write(named("s-junk"), "no done file \u{1b} at all").expect("a file");
        fs::write(named("s-other"), "{\"sessions\": []}").expect("a file");
        fs::create_dir(named("s-folder")).expect("a folder");
        let long = fs::File::create(named("s-long")).expect("a file");
        long.set_len((1 << 20) + 1).expect("sized");
        write_done(dir.path(), "s-linked");
        std::os::unix::fs::symlink(dir.path().join("s-linked.done.json"), named("s-linked"))
            .expect("a link");
        let before = crate::lines::said().len();
        let mut look = |look: &str| {
            let done = hands.done().expect("the handover is read");
            let carried: Vec<&str> = done.iter().map(|one| one.session.as_str()).collect();
            assert_eq!(carried, ["s-first"], "at the {look} look");
        };
        look("first");
        look("second");
        // Another thing at its name since, with another why.
        fs::remove_file(named("s-junk")).expect("removed");
        fs::create_dir(named("s-junk")).expect("a folder");
        look("third");

        let said = said_of(quest, before);
        for (session, why) in [
            ("s-junk", "since it holds no carry's done file:"),
            ("s-other", "since it holds no carry's done file:"),
            ("s-folder", "since it is no file:"),
            (
                "s-long",
                "since it is longer than the 1048576 bytes read of one:",
            ),
            ("s-linked", "since it can't be read ("),
        ] {
            let of: Vec<&String> = said
                .iter()
                .filter(|line| line.contains(&format!("{session}.done.json")))
                .collect();
            assert_eq!(of.len(), 1, "{session}'s is said once: {said:?}");
            assert!(
                of[0].contains(why) && of[0].contains("move it out of the handover"),
                "with why and what mends it: {of:?}"
            );
        }
        assert_eq!(said.len(), 5, "and no other is said: {said:?}");
        assert!(
            said.iter().all(|line| !line.contains("at all")),
            "nor anything of what one holds: {said:?}"
        );
    }

    /// Hands for carrying `quest` from this machine, with the folder
    /// its places are under and its handover here, made.
    fn hands_at(quest: &str) -> (tempfile::TempDir, std::path::PathBuf, super::Through) {
        let dir = tempfile::tempdir().expect("places");
        let places = super::Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let host = rustix::system::uname()
            .nodename()
            .to_string_lossy()
            .into_owned();
        let at = handover(&places.scratch, quest, &host);
        fs::create_dir_all(&at).expect("a handover");
        let socket = dir.path().join("work.sock");
        let hands = super::Through::new(socket, places, quest, Duration::from_secs(1));
        (dir, at, hands)
    }

    /// The lines this thread's log was said of `quest` since its first
    /// `before`.
    fn said_of(quest: &str, before: usize) -> Vec<String> {
        let of = |line: &&String| line.contains(quest);
        crate::lines::said()[before..]
            .iter()
            .filter(of)
            .cloned()
            .collect()
    }

    // Council 000083: a pipe at a done file's name, which anything
    // writing in a handover can make, was opened as a file is, and with
    // no writer that never returns: the carry hung, its sessions told,
    // with nothing said.
    #[test]
    fn a_pipe_at_a_done_files_name_holds_no_carry() {
        use super::Hands;
        let quest = "QEST-20261205-PIPED0";
        let (_dir, at, mut hands) = hands_at(quest);
        write_done(&at, "s-first");
        let made = std::process::Command::new("mkfifo")
            .arg(at.join("s-pipe.done.json"))
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "a pipe");
        let (tell, told) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let done = hands.done().map(|done| done.len());
            let _ = tell.send((done, said_of(quest, 0)));
        });
        let (done, said) = told
            .recv_timeout(Duration::from_secs(10))
            .expect("the handover is read, a pipe in it");
        assert_eq!(done, Ok(1), "and what is beside the pipe is carried");
        assert!(
            said.len() == 1 && said[0].contains("s-pipe.done.json"),
            "the pipe is said: {said:?}"
        );
        assert!(
            said[0].contains("since it is no file:"),
            "with why: {said:?}"
        );
    }

    // Council 000083: a carry fills a log no further than its sixteen
    // strays, which any file that can't be read now counts toward, and
    // nothing held it to them.
    #[test]
    fn no_more_than_sixteen_done_files_are_said_to_start_nothing() {
        use super::Hands;
        let quest = "QEST-20261205-MANYST";
        let (_dir, at, mut hands) = hands_at(quest);
        for one in 0..17 {
            fs::write(at.join(format!("s-junk{one:02}.done.json")), "junk").expect("a file");
        }
        let before = crate::lines::said().len();
        for _ in 0..2 {
            let done = hands.done().expect("the handover is read");
            assert!(done.is_empty(), "none of them is carried: {done:?}");
        }
        let said = said_of(quest, before);
        assert_eq!(said.len(), 16, "sixteen are said, each once: {said:?}");
        assert!(
            said.iter().all(|line| !line.contains("s-junk16")),
            "the first sixteen by name: {said:?}"
        );
    }

    #[test]
    fn a_session_carried_again_after_it_started_is_carried_again() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        write_done(handover, "s-first");
        mark_started(handover, "s-first", "tern", None).expect("marked");
        write_done(handover, "s-first");
        let later = SystemTime::now() + Duration::from_secs(60);
        fs::File::options()
            .write(true)
            .open(handover.join("s-first.done.json"))
            .and_then(|file| file.set_modified(later))
            .expect("written after its mark");
        assert_eq!(
            sessions(handover),
            ["s-first"],
            "a done file newer than its mark is a carry of its own"
        );
    }

    #[test]
    fn a_carry_taken_again_sees_the_same_last_start_and_one_since_another() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let before = || {
            unstarted(handover)
                .expect("read")
                .into_iter()
                .map(|(one, _)| one.started_before)
                .collect::<Vec<_>>()
        };
        write_done(handover, "s-first");
        assert_eq!(before(), [None], "never started from here");
        mark_started(handover, "s-first", "tern", None).expect("marked");
        let mark = handover.join("s-first.started");
        let earlier = SystemTime::now() - Duration::from_secs(120);
        fs::File::options()
            .write(true)
            .open(&mark)
            .and_then(|file| file.set_modified(earlier))
            .expect("marked before it was carried again");
        write_done(handover, "s-first");
        let first = before();
        assert!(first[0].is_some(), "carried since it started: {first:?}");
        write_done(handover, "s-first");
        assert_eq!(before(), first, "the same, taken again before it starts");
        mark_started(handover, "s-first", "tern", None).expect("marked");
        fs::File::options()
            .write(true)
            .open(&mark)
            .and_then(|file| file.set_modified(earlier + Duration::from_secs(60)))
            .expect("marked again");
        write_done(handover, "s-first");
        assert_ne!(before(), first, "another once it started again");
    }

    /// What `session`'s cell brings, with one tie.
    fn brought(session: &str, strength: f64) -> Brought {
        Brought {
            session: session.to_owned(),
            cell: "BUSY01".to_owned(),
            ties: vec![json!({"key": "tie:BUSY01~KESTRL", "kind": "tie", "strength": strength})],
            talk: None,
            formed: Vec::new(),
        }
    }

    #[test]
    fn a_cells_ties_go_whole_beside_its_done_file() {
        let dir = tempfile::tempdir().expect("a handover");
        let handover = &dir.path().join("skiff");
        put_brought(handover, &brought("s-busy01", 1.0)).expect("put, its handover made");
        write_done(handover, "s-busy01");
        let read = || -> Value {
            let file = fs::read_to_string(handover.join("s-busy01.cell.json")).expect("written");
            serde_json::from_str(&file).expect("whole")
        };
        put_brought(handover, &brought("s-busy01", 2.5)).expect("put");
        assert_eq!(
            read(),
            json!({
                "session": "s-busy01",
                "cell": "BUSY01",
                "ties": [{"key": "tie:BUSY01~KESTRL", "kind": "tie", "strength": 2.5}],
                "talk": null,
                "formed": [],
            }),
            "beside its done file, saying its five fields"
        );
        put_brought(handover, &brought("s-busy01", 3.0)).expect("put again");
        assert_eq!(
            read()["ties"],
            json!([{"key": "tie:BUSY01~KESTRL", "kind": "tie", "strength": 3.0}]),
            "a carry taken again replaces it rather than adding to it"
        );
        assert_eq!(
            fs::read_dir(handover).expect("listed").count(),
            2,
            "and nothing but it and the done file is left there"
        );
        // Where its aside file could be written, an id climbing out would
        // put its cell above the handover, but for being refused.
        fs::create_dir(handover.join("...")).expect("a folder named for a climb");
        for odd in ["../s-elsewhere", "..", ""] {
            assert!(
                put_brought(handover, &brought(odd, 1.0)).is_err(),
                "{odd:?} is refused"
            );
        }
        assert!(
            !dir.path().join("s-elsewhere.cell.json").exists(),
            "and nothing is put above the handover"
        );
    }

    #[test]
    fn a_planted_link_at_the_aside_name_is_never_written_through() {
        let dir = tempfile::tempdir().expect("a handover");
        let handover = &dir.path().join("skiff");
        fs::create_dir(handover).expect("made");
        let target = dir.path().join("elsewhere");
        fs::write(&target, "kept").expect("written");
        std::os::unix::fs::symlink(&target, handover.join(".s-busy01.cell.json.part"))
            .expect("a link planted at the aside name");
        put_brought(handover, &brought("s-busy01", 1.0)).expect("put");
        assert_eq!(
            fs::read_to_string(&target).expect("read"),
            "kept",
            "what the link pointed at is untouched"
        );
        assert!(
            handover.join("s-busy01.cell.json").is_file(),
            "and the cell is put"
        );
    }

    #[test]
    fn only_the_cells_of_done_files_started_or_gone_are_taken_away_but_those_kept() {
        let dir = tempfile::tempdir().expect("a handover");
        let handover = &dir.path().join("skiff");
        let cell = |session: &str| {
            put_brought(handover, &brought(session, 1.0)).expect("put");
        };
        // An earlier carry's, which finished: its done file started.
        cell("s-busy01");
        write_done(handover, "s-busy01");
        mark_started(handover, "s-busy01", "tern", None).expect("marked");
        // A session that refused an earlier carry: no done file.
        cell("s-refuse");
        // A failed attempt's, its done file not yet started.
        cell("s-naps02");
        write_done(handover, "s-naps02");
        // One this carry brings afresh, though its done file started.
        cell("s-there3");
        write_done(handover, "s-there3");
        mark_started(handover, "s-there3", "tern", None).expect("marked");
        // Planted by something that writes the handover: no cell.
        fs::create_dir(handover.join("s-plant.cell.json")).expect("a folder");
        let keeping = BTreeSet::from(["s-there3".to_owned()]);
        assert_eq!(
            forget_stale(handover, &keeping),
            Ok(vec!["s-busy01".to_owned(), "s-refuse".to_owned()]),
            "the cells an earlier carry left, finished or refused, go"
        );
        let cells = |session: &str| handover.join(format!("{session}.cell.json")).exists();
        assert!(
            cells("s-naps02") && cells("s-there3") && cells("s-plant"),
            "a failed attempt's cell beside its work stays, one kept stays, and a folder \
             planted under a cell's name is passed over"
        );
        assert!(
            ["s-busy01", "s-naps02", "s-there3"]
                .iter()
                .all(|one| handover.join(format!("{one}.done.json")).exists()),
            "and every done file stays"
        );
        assert_eq!(
            forget_stale(&dir.path().join("tern"), &keeping),
            Ok(Vec::new()),
            "a handover not made yet holds nothing to take away"
        );
    }

    #[test]
    fn a_mark_is_made_only_for_a_plain_session_id() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path().join("skiff");
        fs::create_dir(&handover).expect("this machine's handover");
        for odd in ["../s-elsewhere", "..", "", "s-first\ntern"] {
            assert!(
                mark_started(&handover, odd, "tern", None).is_err(),
                "{odd:?} is refused"
            );
        }
        assert_eq!(
            fs::read_dir(handover.parent().expect("above"))
                .expect("listed")
                .count(),
            1,
            "and nothing was written outside the handover"
        );
    }

    #[test]
    fn only_a_refusal_written_since_the_carry_began_counts() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        for (session, at) in [
            ("s-before", "2026-11-15T15:59:59Z"),
            ("s-since", "2026-11-15T16:00:01Z"),
        ] {
            fs::write(
                handover.join(format!("{session}.refused.json")),
                format!(r#"{{"session": "{session}", "why": "it holds a lease", "at": "{at}"}}"#),
            )
            .expect("a refusal");
        }
        write_done(handover, "s-done");
        let since = || {
            [Refused {
                session: "s-since".to_owned(),
                why: "it holds a lease".to_owned(),
            }]
        };
        assert_eq!(
            refusals(handover, began).expect("read"),
            since(),
            "an earlier carry's refusal, and a done file, aren't this one's"
        );

        let old = handover.join("s-old.refused.json");
        fs::write(&old, "{\"session\": \"s-o").expect("broken");
        let before = SystemTime::from(began) - Duration::from_secs(60);
        fs::File::options()
            .write(true)
            .open(&old)
            .and_then(|file| file.set_modified(before))
            .expect("dated before the carry");
        assert_eq!(
            refusals(handover, began).expect("read"),
            since(),
            "a file changed before the carry is passed over unread, broken or not"
        );

        let half = handover.join("s-half.refused.json");
        fs::write(&half, r#"{"session": "s-half", "why": "it is mid-re"#).expect("half");
        assert_eq!(
            refusals(handover, began).expect("read"),
            since(),
            "one caught half written waits for the next look"
        );
        fs::write(
            &half,
            r#"{"session": "s-half", "why": "it is mid-rebase", "at": "2026-11-15T16:00:02Z"}"#,
        )
        .expect("whole");
        assert_eq!(
            refusals(handover, began).expect("read")[0].why,
            "it is mid-rebase",
            "and gives its reason once whole"
        );
        fs::remove_file(&half).expect("removed");

        fs::write(
            handover.join("s-more.refused.json"),
            r#"{"session": "s-more", "why": "a lease", "at": "2026-11-15T16:00:02Z", "by": "x"}"#,
        )
        .expect("with more");
        assert_eq!(
            refusals(handover, began).expect("read"),
            since(),
            "one saying more than a refusal does isn't read as one"
        );

        fs::write(
            handover.join("s-odd.refused.json"),
            r#"{"session": "s-since", "why": "a lease", "at": "2026-11-15T16:00:02Z"}"#,
        )
        .expect("another's name");
        assert!(
            refusals(handover, began).is_err(),
            "one naming another session than its file stops the carry"
        );
    }

    #[test]
    fn a_worker_is_given_a_quest_free_of_secrets_and_the_persons_own_any_quest() {
        use super::{Hands, Places, Through};
        use crate::declared::Declared;
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261115-HARBOR";
        fs::create_dir_all(places.record(quest)).expect("its record");
        let notes = places.scratch.join(quest).join("handover").join("skiff");
        fs::create_dir_all(&notes).expect("a handover");
        fs::write(notes.join("s-busy01.done.json"), "{}").expect("a done file");
        let machine = |name: &str, takes: Option<bool>| facts::Machine {
            worker: takes.is_some(),
            declared: takes.map(|takes| Declared {
                takes_carries: takes,
                ..Declared::default()
            }),
            ..facts::measure(name, &facts::Sources::nowhere())
        };
        let mut cloud = machine("kestrel", None);
        cloud.declared = Some(Declared {
            costs_money: true,
            ..Declared::default()
        });
        let machines = vec![
            machine("skiff", None),
            machine("tern", Some(true)),
            machine("wren", Some(false)),
            machine("osprey", None),
            cloud,
        ];
        let mut hands = Through::new(
            dir.path().join("work.sock"),
            places.clone(),
            quest,
            Duration::from_secs(1),
        )
        .asking(Box::new(move |request| match request {
            Request::Machines => Ok(Response::Machines(machines.clone())),
            other => Err(format!("asked {other:?}")),
        }));
        hands.share(quest, "osprey").expect("shared");
        assert!(
            !places.given("osprey", quest),
            "one of the person's own is given nothing"
        );
        hands
            .share(quest, "kestrel")
            .expect("shared to one of the person's own in the cloud");
        assert!(
            !places.given("kestrel", quest),
            "which, paid for but lent by no provider, is shared as any of theirs"
        );
        assert_eq!(
            hands.share(quest, "wren"),
            Err(ground::takes_none("wren")),
            "a worker taking none is given nothing"
        );
        hands.share(quest, "tern").expect("given");
        assert!(
            places.given("tern", quest),
            "a worker taking carries is given it"
        );
        let login = notes.join("cells").join("auth.json");
        fs::create_dir_all(notes.join("cells")).expect("a cells folder");
        fs::write(&login, "{}").expect("a login");
        fs::remove_dir_all(places.state.join("given")).expect("the gift taken back");
        assert_eq!(
            hands.share(quest, "tern"),
            Err(format!(
                "{} names a secret, so {quest} isn't given to tern, a worker; its sessions wait \
                 in the handover here, so take the secret out and carry again, or carry to a \
                 machine of the person's own",
                login.display()
            )),
            "a handover holding a login is refused, naming it"
        );
        assert!(!places.given("tern", quest), "and nothing is given");
        assert_eq!(
            (hands.share(quest, "osprey"), hands.share(quest, "kestrel")),
            (Ok(()), Ok(())),
            "while the person's own share it, login and all, in the cloud as on the desk"
        );
    }

    // 259FDF08 8d060ae6: a carry gave its quest to a worker to read, and
    // the session arriving there writes it, its journal for one, so this
    // machine took none of what it wrote: "a worker spoke of QEST-..., a
    // quest it was given to read, so it isn't taken" (77672744's carry
    // to a room, 5 December).
    #[test]
    fn a_carry_to_a_worker_gives_its_quest_to_write() {
        use super::{Hands, Places, Through};
        use crate::declared::Declared;
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let (quest, above) = ("QEST-20261115-HARBOR", "QEST-20261115-ABOVE1");
        let readme = |id: &str, text: &str| {
            fs::create_dir_all(places.record(id)).expect("a record");
            fs::write(places.record(id).join("README.md"), text).expect("a README");
        };
        readme(above, "---\nparent: null\n---\n# Above\n");
        readme(quest, &format!("---\nparent: {above}\n---\n# Harbor\n"));
        fs::create_dir_all(places.scratch.join(quest).join("handover")).expect("a handover");
        let tern = facts::Machine {
            worker: true,
            declared: Some(Declared {
                takes_carries: true,
                ..Declared::default()
            }),
            ..facts::measure("tern", &facts::Sources::nowhere())
        };
        let machines = vec![facts::measure("skiff", &facts::Sources::nowhere()), tern];
        let mut hands = Through::new(
            dir.path().join("work.sock"),
            places.clone(),
            quest,
            Duration::from_secs(1),
        )
        .asking(Box::new(move |request| match request {
            Request::Machines => Ok(Response::Machines(machines.clone())),
            other => Err(format!("asked {other:?}")),
        }));

        let before = crate::lines::said().len();
        hands.share(quest, "tern").expect("given");
        assert!(
            places.given_to_write("tern", quest),
            "the session arriving there writes the quest it came with"
        );
        let unshare = format!("`mycelium unshare {quest} --from tern`");
        assert!(
            crate::lines::said()[before..]
                .iter()
                .any(|line| line.contains("to write, for a carry") && line.contains(&unshare)),
            "and the carry's line names what takes it back, since it stands from here"
        );
        assert!(
            !places.given("tern", above),
            "the quest alone: none above it is given, to write or to read"
        );
        // Written again, the mark would read for a moment as given only
        // to read: locked, it can't be, so a carry made again passes
        // only by leaving it as it stands.
        let mark = places.state.join("given/tern").join(quest);
        fs::set_permissions(&mark, fs::Permissions::from_mode(0o444)).expect("locked");
        hands
            .share(quest, "tern")
            .expect("given again, its mark left as it stood");
        assert!(
            places.given_to_write("tern", quest),
            "and carried there again, it is given to write still"
        );
    }

    // Council 000086 and the desk's row on it, 7 December 2026: a
    // carry out gives its quest to write whoever ordered it, so one to
    // a room a person took the quest back from gave it again with no
    // word that it had been taken back.
    #[test]
    fn a_carry_to_a_machine_its_quest_was_taken_back_from_says_so() {
        use super::{Hands, Places, Through};
        use crate::declared::Declared;
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261115-HARBOR";
        fs::create_dir_all(places.record(quest)).expect("a record");
        fs::write(places.record(quest).join("README.md"), "# Harbor\n").expect("a README");
        fs::create_dir_all(places.scratch.join(quest).join("handover")).expect("a handover");
        let tern = facts::Machine {
            worker: true,
            declared: Some(Declared {
                takes_carries: true,
                ..Declared::default()
            }),
            ..facts::measure("tern", &facts::Sources::nowhere())
        };
        let machines = vec![facts::measure("skiff", &facts::Sources::nowhere()), tern];
        let socket = dir.path().join("work.sock");
        let mut hands = Through::new(socket, places.clone(), quest, Duration::from_secs(1)).asking(
            Box::new(move |request| match request {
                Request::Machines => Ok(Response::Machines(machines.clone())),
                other => Err(format!("asked {other:?}")),
            }),
        );
        let says = |before: usize| {
            crate::lines::said()[before..]
                .iter()
                .any(|line| line.contains("was taken back from tern here at "))
        };

        let before = crate::lines::said().len();
        hands.share(quest, "tern").expect("given");
        assert!(
            !says(before),
            "never taken back, a carry says nothing of it"
        );
        places.take_back("tern", quest).expect("taken back by hand");
        let at = places.taken_back("tern", quest).expect("it reads");
        let before = crate::lines::said().len();
        hands.share(quest, "tern").expect("given again, by a carry");
        let said = format!(
            "mycelium: {quest} was taken back from tern here at {}, and this carry gives \
             tern it to write again; tern's own seats still start none of it here until a \
             person shares it with tern by hand",
            at.expect("a time kept")
        );
        assert!(
            crate::lines::said()[before..].contains(&said),
            "it says the quest was taken back, and that it lifts nothing: {said}"
        );
    }

    // #842's council: a carry whose quest couldn't be given to write said
    // the worker isn't served it, which it may be, and not where the
    // sessions, ended here by then, wait.
    #[test]
    fn a_carry_that_cant_give_its_quest_to_write_says_where_its_sessions_wait() {
        use super::{Hands, Places, Through};
        use crate::declared::Declared;
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261115-HARBOR";
        fs::create_dir_all(places.record(quest)).expect("a record");
        fs::write(places.record(quest).join("README.md"), "# Harbor\n").expect("a README");
        fs::create_dir_all(places.scratch.join(quest).join("handover")).expect("a handover");
        let tern = facts::Machine {
            worker: true,
            declared: Some(Declared {
                takes_carries: true,
                ..Declared::default()
            }),
            ..facts::measure("tern", &facts::Sources::nowhere())
        };
        let machines = vec![facts::measure("skiff", &facts::Sources::nowhere()), tern];
        let mut hands = Through::new(
            dir.path().join("work.sock"),
            places.clone(),
            quest,
            Duration::from_secs(1),
        )
        .asking(Box::new(move |request| match request {
            Request::Machines => Ok(Response::Machines(machines.clone())),
            other => Err(format!("asked {other:?}")),
        }));
        // Where tern's marks go takes no new one.
        let given = places.state.join("given/tern");
        fs::create_dir_all(&given).expect("its marks' folder");
        fs::set_permissions(&given, fs::Permissions::from_mode(0o555)).expect("locked");
        if fs::write(given.join(".probe"), "").is_ok() {
            fs::set_permissions(&given, fs::Permissions::from_mode(0o755)).expect("unlocked");
            eprintln!("skipped: a folder locked 0o555 is writable here, as it is to root");
            return;
        }

        let refused = hands.share(quest, "tern");
        fs::set_permissions(&given, fs::Permissions::from_mode(0o755)).expect("unlocked");
        let why = refused.expect_err("a mark that can't be written fails the carry");
        assert!(
            why.contains("to write") && why.contains("its sessions wait in the handover here"),
            "it says what wasn't done and where the sessions wait: {why}"
        );
        assert!(
            !why.contains("isn't served"),
            "and not that tern is served none of it, which it can't tell: {why}"
        );
        assert!(
            why.contains(&format!("`mycelium unshare {quest} --from tern`")),
            "and what takes back a mark left half written: {why}"
        );
        assert!(!places.given_to_write("tern", quest), "none was given");
    }

    /// A node opened again knows a worker only once its link is let in
    /// again, so a carry ordered to a machine out of reach is refused
    /// rather than taken as one of the person's own.
    #[test]
    fn a_machine_out_of_reach_is_carried_nothing() {
        use super::{Hands, Places, Through};
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let here = facts::measure("skiff", &facts::Sources::nowhere());
        let mut away = facts::measure("tern", &facts::Sources::nowhere());
        away.state = facts::Readiness::Unreachable;
        let near = facts::measure("wren", &facts::Sources::nowhere());
        let machines = vec![here, away, near];
        let mut hands = Through::new(
            dir.path().join("work.sock"),
            places,
            "QEST-20261115-HARBOR",
            Duration::from_secs(1),
        )
        .asking(Box::new(move |request| match request {
            Request::Machines => Ok(Response::Machines(machines.clone())),
            other => Err(format!("asked {other:?}")),
        }));
        assert_eq!(
            hands.lent("tern"),
            Err("tern is out of reach, so nothing is carried there now".to_owned()),
            "whether it is a worker can't be told until its link is back"
        );
        // Followup 554: by the share the sessions have carried into the
        // handover, so its refusal says where they wait.
        assert_eq!(
            hands.share("QEST-20261115-HARBOR", "tern"),
            Err(
                "tern went out of reach once the carry found it, so QEST-20261115-HARBOR \
                 isn't shared there; its sessions wait in the handover here, so carry again \
                 once tern is back, or carry to another machine"
                    .to_owned()
            ),
            "nor is it shared, as one of the person's own, after the carry found it, and \
             the refusal says where its sessions wait"
        );
        assert_eq!(
            hands.lent("wren"),
            Ok(super::Lent::Not),
            "one in reach is what it said"
        );
    }

    /// Followup 554: a machine gone from the node's machines between the
    /// find and the share is shared as one of the person's own, screened
    /// for no secret, but given nothing, so a worker's link there, which
    /// serves only the quests given to it, is served none of it.
    #[test]
    fn a_machine_gone_since_the_find_is_given_nothing() {
        use super::{Hands, Places, Through};
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261115-HARBOR";
        fs::create_dir_all(places.record(quest)).expect("its record");
        let notes = places.scratch.join(quest).join("handover").join("skiff");
        fs::create_dir_all(notes.join("cells")).expect("a handover");
        fs::write(notes.join("s-busy01.done.json"), "{}").expect("a done file");
        fs::write(notes.join("cells").join("auth.json"), "{}").expect("a login");
        let machines = vec![facts::measure("skiff", &facts::Sources::nowhere())];
        let mut hands = Through::new(
            dir.path().join("work.sock"),
            places.clone(),
            quest,
            Duration::from_secs(1),
        )
        .asking(Box::new(move |request| match request {
            Request::Machines => Ok(Response::Machines(machines.clone())),
            other => Err(format!("asked {other:?}")),
        }));
        hands
            .share(quest, "tern")
            .expect("shared with this machine's links, as one of the person's own");
        assert!(
            !places.given("tern", quest),
            "but given nothing, so a worker's link there is served none of it"
        );
    }

    /// Followup 544(1): a machine whose link dropped after it spoke this
    /// run is known as it was, worker or not, so a carry to it waits for
    /// the node to dial it again rather than being refused.
    #[test]
    fn a_machine_out_of_reach_a_link_spoke_of_this_run_is_carried_as_known() {
        use super::{Hands, Lent, Places, Through};
        use crate::declared::Declared;
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261115-HARBOR";
        fs::create_dir_all(places.record(quest)).expect("its record");
        let notes = places.scratch.join(quest).join("handover").join("skiff");
        fs::create_dir_all(&notes).expect("a handover");
        fs::write(notes.join("s-busy01.done.json"), "{}").expect("a done file");
        let dropped = |name: &str, worker: bool| facts::Machine {
            state: facts::Readiness::Unreachable,
            heard: facts::Heard::ThisRun,
            worker,
            declared: worker.then(|| Declared {
                takes_carries: true,
                ..Declared::default()
            }),
            ..facts::measure(name, &facts::Sources::nowhere())
        };
        let machines = vec![
            facts::measure("skiff", &facts::Sources::nowhere()),
            dropped("osprey", false),
            dropped("tern", true),
        ];
        let mut hands = Through::new(
            dir.path().join("work.sock"),
            places.clone(),
            quest,
            Duration::from_secs(1),
        )
        .asking(Box::new(move |request| match request {
            Request::Machines => Ok(Response::Machines(machines.clone())),
            other => Err(format!("asked {other:?}")),
        }));
        assert_eq!(
            (hands.lent("osprey"), hands.lent("tern")),
            (Ok(Lent::Not), Ok(Lent::TakesCarries)),
            "each is what its link said before it dropped"
        );
        hands.share(quest, "tern").expect("given");
        assert!(
            places.given("tern", quest),
            "a worker is given the quest as a worker, though out of reach"
        );
        hands.share(quest, "osprey").expect("shared");
        assert!(
            !places.given("osprey", quest),
            "and one of the person's own is shared as theirs"
        );
    }

    #[test]
    fn a_machine_its_node_names_is_given_the_quest_its_carry_shares() {
        use super::{Hands, Places, Through};
        use crate::declared::Declared;
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261115-HARBOR";
        fs::create_dir_all(places.record(quest)).expect("its record");
        let notes = places.scratch.join(quest).join("handover").join("skiff");
        fs::create_dir_all(&notes).expect("a handover");
        fs::write(notes.join("s-busy01.done.json"), "{}").expect("a done file");
        // Lent by a provider's link, as a room is, and named by its node.
        let machine = facts::Machine {
            worker: true,
            held_for: facts::HeldFor::Agents,
            declared: Some(Declared {
                costs_money: true,
                ..Declared::default()
            }),
            ..facts::measure("osprey", &facts::Sources::nowhere())
        };
        let machines = vec![facts::measure("skiff", &facts::Sources::nowhere()), machine];
        let mut hands = Through::new(
            dir.path().join("work.sock"),
            places.clone(),
            quest,
            Duration::from_secs(1),
        )
        .asking(Box::new(move |request| match request {
            Request::Machines => Ok(Response::Machines(machines.clone())),
            other => Err(format!("asked {other:?}")),
        }));
        hands.share(quest, "osprey").expect("shared to the room");
        assert!(
            places.given_to_write("osprey", quest),
            "its link serves a worker only what it was given, so the room is given it, \
             and to write, as the session arriving there does"
        );
        let login = notes.join("cells").join("auth.json");
        fs::create_dir_all(notes.join("cells")).expect("a cells folder");
        fs::write(&login, "{}").expect("a login");
        fs::remove_dir_all(places.state.join("given")).expect("the gift taken back");
        assert_eq!(
            hands.share(quest, "osprey"),
            Err(format!(
                "{} names a secret, so {quest} isn't given to osprey, a room lent for agents; \
                 its sessions wait in the handover here, so take the secret out and carry \
                 again, or carry to a machine of the person's own",
                login.display()
            )),
            "a handover holding a login is refused a room, as a worker, naming it"
        );
        assert!(!places.given("osprey", quest), "and nothing is given");
    }

    // 8 December 2026: the first carry from one room to the room
    // beside it ended its seat on the first and started its arrival
    // on the second, which waited ten minutes for a handover and
    // found none. Neither room's log says a file of it was asked or
    // sent, and the first room's says of no gift to the second. By
    // reading: a room reaches the room beside it by no provider's
    // link, so, paid for and naming no day it leaves, that room read
    // as one of the person's own in the cloud and was given nothing,
    // and two workers' link says of a quest only what was given.
    #[test]
    fn a_machine_gives_the_machine_beside_it_the_quest_its_carry_shares() {
        use super::{Hands, Places, Through};
        use crate::declared::Declared;
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261115-HARBOR";
        fs::create_dir_all(places.record(quest)).expect("its record");
        let notes = places.scratch.join(quest).join("handover").join("skiff");
        fs::create_dir_all(&notes).expect("a handover");
        fs::write(notes.join("s-busy01.done.json"), "{}").expect("a done file");
        // Paid for, as a room says it is, and reached by no provider's
        // link, as one room reaches another: by a key's.
        let paid = |name: &str| facts::Machine {
            declared: Some(Declared {
                costs_money: true,
                ..Declared::default()
            }),
            ..facts::measure(name, &facts::Sources::nowhere())
        };
        let lasting = facts::measure("wren", &facts::Sources::nowhere());
        // This machine first, as the node answers them: a room too.
        let machines = vec![paid("skiff"), paid("tern"), lasting];
        let mut hands = Through::new(
            dir.path().join("work.sock"),
            places.clone(),
            quest,
            Duration::from_secs(1),
        )
        .asking(Box::new(move |request| match request {
            Request::Machines => Ok(Response::Machines(machines.clone())),
            other => Err(format!("asked {other:?}")),
        }));
        hands
            .share(quest, "tern")
            .expect("shared to the room beside");
        assert!(
            places.given_to_write("tern", quest),
            "the link between two workers says of a quest only what was given, so the \
             room beside this one is given it, as a room is by the machine that made it"
        );
        hands
            .share(quest, "wren")
            .expect("shared to a lasting machine");
        assert!(
            !places.given("wren", quest),
            "while one of the person's own is given nothing by a room either"
        );
        let login = notes.join("cells").join("auth.json");
        fs::create_dir_all(notes.join("cells")).expect("a cells folder");
        fs::write(&login, "{}").expect("a login");
        fs::remove_dir_all(places.state.join("given")).expect("the gift taken back");
        let refused = hands
            .share(quest, "tern")
            .expect_err("a login is refused it");
        assert_eq!(
            refused,
            format!(
                "{} names a secret, so {quest} isn't given to tern, a worker as this machine \
                 is; its sessions wait in the handover here, so take the secret out and \
                 carry again, or carry to a machine of the person's own",
                login.display()
            ),
            "a handover holding a login is refused the room beside, as any worker"
        );
        assert!(!places.given("tern", quest), "and nothing is given");
    }

    // The council on the change below (000109), 8 December 2026: it
    // told a machine and its maker by either machine's word of who
    // made it. By reading the link, the end of a machine that
    // declares itself a worker, toward one it made that declares so
    // too and that no provider's link reaches, is a worker's beside
    // it, which serves only what was given: so a maker carrying to
    // such a machine only offered its quest, and its handover would
    // never cross, where the change before gave it. Only this
    // machine's own record of which machine made it tells its link
    // with that maker apart, so only that leaves the gift out.
    #[test]
    fn a_maker_gives_its_quest_to_a_worker_it_made_that_no_providers_link_reaches() {
        use super::{Hands, Places, Through};
        use crate::declared::Declared;
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261115-HARBOR";
        fs::create_dir_all(places.record(quest)).expect("its record");
        let notes = places.scratch.join(quest).join("handover").join("kestrel");
        fs::create_dir_all(&notes).expect("a handover");
        fs::write(notes.join("s-busy01.done.json"), "{}").expect("a done file");
        let paid = |name: &str, made_by: Option<&str>| facts::Machine {
            declared: Some(Declared {
                costs_money: true,
                ..Declared::default()
            }),
            made_by: made_by.map(str::to_owned),
            talked: None,
            ..facts::measure(name, &facts::Sources::nowhere())
        };
        let mut maker = Through::new(
            dir.path().join("work.sock"),
            places.clone(),
            quest,
            Duration::from_secs(1),
        )
        .asking(Box::new(move |request| match request {
            Request::Machines => Ok(Response::Machines(vec![
                paid("kestrel", None),
                paid("tern", Some("kestrel")),
            ])),
            other => Err(format!("asked {other:?}")),
        }));
        maker.share(quest, "tern").expect("shared with tern");
        assert!(
            places.given_to_write("tern", quest),
            "a machine this one made, a worker as this one is that no provider's link \
             reaches, is given the quest to write, whatever it says of who made it"
        );
    }

    // The council on the gift to a room beside (000106): the gift
    // fell wherever both machines declare themselves a worker, so a
    // room carrying to the paid-for machine that made it was refused
    // on a login it had carried, and each carry that gave already
    // said the new words of the machine it gave to. A machine's own
    // maker is no worker beside it. The maker's side of this was
    // wrong as first written here, and is held by the test above.
    #[test]
    fn a_worker_and_the_machine_that_made_it_share_as_before_the_gift_to_a_worker_beside() {
        use super::{Hands, Places, Through};
        use crate::declared::Declared;
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261115-HARBOR";
        fs::create_dir_all(places.record(quest)).expect("its record");
        let notes = places.scratch.join(quest).join("handover").join("skiff");
        fs::create_dir_all(notes.join("cells")).expect("a handover");
        fs::write(notes.join("s-busy01.done.json"), "{}").expect("a done file");
        let login = notes.join("cells").join("auth.json");
        fs::write(&login, "{}").expect("a login");
        // Paid for, as a room says it is, and as one of the person's
        // own in the cloud is; made by the machine named, by its own
        // word.
        let paid = |name: &str, made_by: Option<&str>| facts::Machine {
            declared: Some(Declared {
                costs_money: true,
                ..Declared::default()
            }),
            made_by: made_by.map(str::to_owned),
            talked: None,
            ..facts::measure(name, &facts::Sources::nowhere())
        };
        // The carry's hands on a machine whose node answers
        // `machines`, this machine first.
        let sharing = |machines: Vec<facts::Machine>| {
            Through::new(
                dir.path().join("work.sock"),
                places.clone(),
                quest,
                Duration::from_secs(1),
            )
            .asking(Box::new(move |request| match request {
                Request::Machines => Ok(Response::Machines(machines.clone())),
                other => Err(format!("asked {other:?}")),
            }))
        };
        let mut room = sharing(vec![paid("skiff", Some("kestrel")), paid("kestrel", None)]);
        room.share(quest, "kestrel")
            .expect("shared with the machine that made this one, login and all");
        assert!(
            !places.given("kestrel", quest),
            "a room's link with the machine that made it serves every quest shared, so \
             that machine is offered the quest and given nothing, as it was"
        );
        let mut maker = sharing(vec![paid("kestrel", None), paid("tern", Some("kestrel"))]);
        let refused = maker
            .share(quest, "tern")
            .expect_err("a login is refused a worker beside this one");
        assert!(
            refused.contains(" isn't given to tern, a worker as this machine is; "),
            "a machine this one made is a worker beside it to its own end: {refused}"
        );
        // Lent by a provider's link for agents, as a room is.
        let worker = facts::Machine {
            worker: true,
            held_for: facts::HeldFor::Agents,
            ..paid("wren", None)
        };
        let mut beside = sharing(vec![paid("skiff", None), worker]);
        let refused = beside
            .share(quest, "wren")
            .expect_err("a login is refused a worker");
        assert!(
            refused.contains(" isn't given to wren, a room lent for agents; "),
            "a machine reached as a provider's worker is named as it was: {refused}"
        );
    }

    // A session carried from one room to another writes its quest's
    // record where it lands, and the node that asked the carry takes
    // nothing a worker says of a quest it wasn't given.
    #[test]
    fn a_carry_asked_of_another_node_seats_the_worker_it_goes_to() {
        use super::{Places, session_for_asked};
        use crate::declared::Declared;
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261115-HARBOR";
        fs::create_dir_all(places.record(quest)).expect("its record");
        places.offer(quest, &[]).expect("shared from here");
        let named = |name: &str| facts::measure(name, &facts::Sources::nowhere());
        // Lent by a provider's link, as a room is, and named by its node.
        let room = |name: &str| facts::Machine {
            worker: true,
            held_for: facts::HeldFor::Agents,
            declared: Some(Declared {
                costs_money: true,
                ..Declared::default()
            }),
            ..named(name)
        };
        let asked = (quest, "tern");

        session_for_asked(&places, asked, &room("osprey"), &Guarded::of(&[])).expect("seated");
        assert!(
            places.given_a_session("osprey", quest),
            "a room is served only what it was given, so it is given a seat on the quest \
             a carry asked of another node brings it, and what its session writes comes back"
        );

        // By hand: with the check for a worker dropped, this leg fails.
        session_for_asked(&places, asked, &named("wren"), &Guarded::of(&[])).expect("asked");
        assert!(
            !places.given("wren", quest),
            "one of the person's own is served every quest, so it is given none"
        );

        // By hand: with one that takes no carries here given none,
        // this leg fails.
        let takes_none = facts::Machine {
            worker: true,
            ..named("crane")
        };
        session_for_asked(&places, asked, &takes_none, &Guarded::of(&[])).expect("seated");
        assert!(
            places.given_a_session("crane", quest),
            "whether a worker takes carries is the asked node's to judge, by its own \
             word of it, so one this node reads as taking none is seated all the same"
        );

        places.give("heron", quest).expect("given to read");
        session_for_asked(&places, asked, &room("heron"), &Guarded::of(&[])).expect("seated");
        assert!(
            places.given_a_session("heron", quest),
            "a room given the quest only to read is given the seat too"
        );

        places
            .give_to_write("egret", quest)
            .expect("given to write");
        session_for_asked(&places, asked, &room("egret"), &Guarded::of(&[]))
            .expect("left as it stands");
        assert!(
            places.given_to_write("egret", quest),
            "a room given the quest whole keeps it whole, a seat being less"
        );

        // No folder can be made under a file, so the mark can't be.
        fs::remove_dir_all(places.state.join("given")).expect("the gifts taken away");
        fs::write(places.state.join("given"), "").expect("a file where the gifts go");
        let refused = session_for_asked(&places, asked, &room("osprey"), &Guarded::of(&[]))
            .expect_err("a seat that can't be marked refuses the carry");
        assert!(
            refused.starts_with(&format!(
                "{quest} couldn't be given to osprey as a seat, so what a session carried \
                 there wrote of it wouldn't come back here, and nothing is asked of tern; \
                 carry again once it can be: "
            )),
            "said before anything is asked, with what to do: {refused}"
        );
    }

    // Council 000001 of 6 December: a seat on a quest this machine
    // doesn't share brings nothing home and no end of it takes the seat
    // back, one on a quest a worker began lets another worker ask its
    // gates, and a room read as no worker until its link comes back was
    // given none. Given no seat at all, the room a worker-begun quest
    // was carried to kept what its session wrote of the record, so it
    // is seated as one that began the quest too.
    #[test]
    fn a_carry_asked_seats_only_a_shared_quest_and_a_begun_one_as_begun_there() {
        use super::{Places, session_for_asked};
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let named = |name: &str| facts::measure(name, &facts::Sources::nowhere());
        let room = facts::Machine {
            worker: true,
            held_for: facts::HeldFor::Agents,
            ..named("osprey")
        };
        let shared = |quest: &str| {
            fs::create_dir_all(places.record(quest)).expect("its record");
            places.offer(quest, &[]).expect("shared from here");
        };
        let anchor = "QEST-20261115-ANCHOR";
        let beacon = "QEST-20261115-BEACON";
        let harbour = "QEST-20261115-HARBOR";

        session_for_asked(&places, (anchor, "tern"), &room, &Guarded::of(&[]))
            .expect("nothing to give");
        assert!(
            !places.given("osprey", anchor),
            "a quest this machine doesn't share is served to no link, so a seat on it \
             would bring nothing home and no end of it would take the seat back"
        );

        shared(beacon);
        let begun = places.state.join("begun").join("plover");
        fs::create_dir_all(&begun).expect("what a worker began");
        fs::write(begun.join(beacon), "").expect("its mark");
        session_for_asked(&places, (beacon, "tern"), &room, &Guarded::of(&[])).expect("seated");
        assert!(
            places.given_a_session("osprey", beacon) && places.began("osprey", beacon),
            "a quest a worker began is here by a worker's word alone, so the room its \
             carry goes to is seated on it as one that began it too: what it writes \
             of the record comes home, and no gate it asks of it is answered"
        );
        // No folder can be made under a file, so heron's mark can't be.
        // By hand: with the seat given before the mark, this leg fails.
        fs::write(places.state.join("begun").join("heron"), "").expect("a file");
        let heron = facts::Machine {
            name: "heron".to_owned(),
            ..room.clone()
        };
        let refused = session_for_asked(&places, (beacon, "tern"), &heron, &Guarded::of(&[]))
            .expect_err("a mark that can't be made refuses the carry");
        assert!(
            !places.given("heron", beacon) && refused.contains("nothing is asked of tern"),
            "the seat is given only once the room is marked as beginning the quest, \
             since given alone it would read as a person's gift: {refused}"
        );

        shared(harbour);
        let unlinked = facts::Machine {
            held_for: facts::HeldFor::Agents,
            ..named("ibis")
        };
        session_for_asked(&places, (harbour, "tern"), &unlinked, &Guarded::of(&[])).expect("asked");
        assert!(
            places.given_a_session("ibis", harbour),
            "a room this node names for agents links as a worker whenever it links, so \
             it is seated though its link has yet to come back since this node started"
        );

        let said = crate::lines::said();
        let says = |all: [&str; 2]| {
            said.iter()
                .any(|line| all.iter().all(|part| line.contains(part)))
        };
        // By hand: with the line of the gift dropped, this leg fails.
        assert!(
            says(["ibis is given a seat on", "unshare"]),
            "the log says the gift and how it is taken back: {said:?}"
        );
        assert!(
            says(["osprey is given no seat on", anchor]),
            "and each seat withheld, so a record left on a room can be traced: {said:?}"
        );
        assert!(
            says(["osprey is given a seat on QEST-20261115-BEACON", "no gate"]),
            "and that a seat on a quest a worker began answers no gate: {said:?}"
        );
    }

    // Council 000003 of 6 December: marks that couldn't be looked at
    // read as a mark that stands, so the room was seated as one that
    // began the quest, on a guess. Nothing then says by whose word the
    // quest is here, so no seat is given until that can be told.
    #[test]
    fn a_carry_asked_seats_no_quest_whose_begun_marks_cant_be_looked_at() {
        use super::{Places, session_for_asked};
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let machine = facts::Machine {
            worker: true,
            held_for: facts::HeldFor::Agents,
            ..facts::measure("osprey", &facts::Sources::nowhere())
        };
        let shared = |quest: &str| {
            fs::create_dir_all(places.record(quest)).expect("its record");
            places.offer(quest, &[]).expect("shared from here");
        };
        let beacon = "QEST-20261115-BEACON";
        let harbour = "QEST-20261115-HARBOR";
        let plover = places.state.join("begun").join("plover");
        fs::create_dir_all(&plover).expect("what a worker began");
        fs::write(plover.join(harbour), "").expect("its mark");

        // What the ask answers is read as it is written, since the
        // answer itself came with the seat that is taken back.
        // By hand: with a room given the quest to read marked as one
        // that began it, as any other room is, this leg fails.
        shared(harbour);
        places.give("osprey", harbour).expect("given to read");
        let gave = session_for_asked(&places, (harbour, "tern"), &machine, &Guarded::of(&[]))
            .expect("seated");
        assert!(
            format!("{gave:?}") == "false"
                && places.given_a_session("osprey", harbour)
                && !places.began("osprey", harbour),
            "a room a person gave a quest a worker began to read is seated with no \
             mark, keeping what that gift answers it"
        );

        shared(beacon);
        let anchor = "QEST-20261115-ANCHOR";
        shared(anchor);
        places.give("osprey", anchor).expect("given to read");
        fs::set_permissions(&plover, fs::Permissions::from_mode(0o000)).expect("locked");
        if places.begun_read(beacon).is_ok() {
            fs::set_permissions(&plover, fs::Permissions::from_mode(0o755)).expect("unlocked");
            eprintln!("skipped: a folder locked 0o000 is looked into here, as it is by root");
            return;
        }
        let gave = session_for_asked(&places, (beacon, "tern"), &machine, &Guarded::of(&[]));
        let read = session_for_asked(&places, (anchor, "tern"), &machine, &Guarded::of(&[]));
        fs::set_permissions(&plover, fs::Permissions::from_mode(0o755)).expect("unlocked");
        // By hand: with the marks looked at whatever the room was
        // given, this leg fails.
        assert!(
            format!("{read:?}") == "Ok(false)"
                && places.given_a_session("osprey", anchor)
                && !places.began("osprey", anchor),
            "one the person gave the quest to read is seated whatever the marks \
             say, so marks that can't be looked at withhold no seat from it: {read:?}"
        );
        assert!(
            format!("{gave:?}") == "Ok(false)"
                && !places.given("osprey", beacon)
                && !places.began("osprey", beacon),
            "whether a worker began the quest couldn't be looked at, so the room is \
             given no seat and no mark on a guess, and the carry is asked all the \
             same: {gave:?}"
        );
        let said = crate::lines::said();
        assert!(
            said.iter().any(|line| {
                line.contains("osprey is given no seat on QEST-20261115-BEACON")
                    && line.contains("couldn't be looked at")
            }),
            "and the log says the seat withheld and why: {said:?}"
        );
    }

    // Council 000007 of 6 December: the seat a carry gave was marked
    // as one a person gives by hand is, so nothing told the two apart
    // once the carry's answer came, and a person's seat, or the quest
    // shared with the room again, went with a carry that landed
    // nowhere. The carry's seat is marked as its own, and is the
    // person's once they give the room the quest again by any word.
    #[test]
    fn a_carry_asked_marks_the_session_it_gives_as_its_own_until_a_person_gives_it() {
        use super::{Places, session_for_asked};
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let machine = facts::Machine {
            worker: true,
            held_for: facts::HeldFor::Agents,
            ..facts::measure("osprey", &facts::Sources::nowhere())
        };
        let harbour = "QEST-20261115-HARBOR";
        fs::create_dir_all(places.record(harbour)).expect("its record");
        places.offer(harbour, &[]).expect("shared from here");
        let mark = || fs::read(places.state.join("given/osprey").join(harbour)).ok();
        let (carried, by_hand) = (b"seat for a carry\n".to_vec(), b"seat\n".to_vec());
        let seated = || {
            let gave = session_for_asked(&places, (harbour, "tern"), &machine, &Guarded::of(&[]));
            format!("{gave:?}")
        };

        // By hand: with the carry's seat marked as one given by hand
        // is, this leg fails.
        assert_eq!(
            (seated(), mark(), places.given_a_session("osprey", harbour)),
            ("Ok(true)".to_owned(), Some(carried.clone()), true),
            "the seat a carry gives is a seat, marked as the carry's own"
        );

        // By hand: with a seat given by hand left as the carry's,
        // or made the person's with no word of it, this leg fails.
        places.give_a_session("osprey", harbour).expect("by hand");
        let said = crate::lines::said();
        assert!(
            mark() == Some(by_hand.clone())
                && said
                    .iter()
                    .any(|line| line.contains("where it was seated for a carry")),
            "given by hand, the seat is the person's from then, which the log says: {said:?}"
        );

        // By hand: with a share that names the room leaving the
        // carry's mark, this leg fails.
        places.take_back("osprey", harbour).expect("taken back");
        assert_eq!((seated(), mark()), ("Ok(true)".to_owned(), Some(carried)));
        places
            .offer_to("osprey", harbour, &[])
            .expect("shared again");
        assert_eq!(
            mark(),
            Some(by_hand.clone()),
            "so it is once the quest is shared with the room again by name"
        );

        // By hand: with a gift to read raised to a seat marked as the
        // carry's own, this leg fails.
        places.take_back("osprey", harbour).expect("taken back");
        places.give("osprey", harbour).expect("given to read");
        assert_eq!(
            (seated(), mark()),
            ("Ok(false)".to_owned(), Some(by_hand)),
            "a gift to read raised to a seat is the person's, as the gift was"
        );
    }

    /// Places sharing HARBOR's quest, which a worker, plover, began,
    /// and osprey, a room lent for agents.
    fn harbour_a_worker_began(dir: &Path) -> (super::Places, crate::facts::Machine) {
        use crate::facts;
        let harbour = "QEST-20261115-HARBOR";
        let places = super::Places {
            quests: dir.join("quests"),
            scratch: dir.join("scratch"),
            home: dir.join("home"),
            state: dir.join("state"),
        };
        let machine = facts::Machine {
            worker: true,
            held_for: facts::HeldFor::Agents,
            ..facts::measure("osprey", &facts::Sources::nowhere())
        };
        fs::create_dir_all(places.record(harbour)).expect("its record");
        places.offer(harbour, &[]).expect("shared from here");
        let plover = places.state.join("begun").join("plover");
        fs::create_dir_all(&plover).expect("what a worker began");
        fs::write(plover.join(harbour), "").expect("its mark");
        (places, machine)
    }

    // A row #1195 left: the mark a carry made of a room as beginning
    // a quest too stood for good, though the carry landed nowhere and
    // its seat was taken back, or its seat was never given. So a
    // room no session ever went to counted the quest among those it
    // began, and a later gift of it by hand answered it no gate.
    #[test]
    fn a_carry_asked_that_lands_nowhere_takes_back_the_begun_mark_it_made() {
        use super::{Owed, session_for_asked, settled};
        let dir = tempfile::tempdir().expect("places");
        let (places, machine) = harbour_a_worker_began(dir.path());
        let harbour = "QEST-20261115-HARBOR";
        let asked = || session_for_asked(&places, (harbour, "tern"), &machine, &Guarded::of(&[]));
        // As the node settles a carry refused: by hand, with its mark
        // as asked taken before the seat is settled, each leg that
        // takes the begun mark fails.
        let after = |owed: Owed| {
            let said = settled(&places, (harbour, "tern"), "osprey", (owed, true));
            said.unwrap_or_default()
        };
        let stands = || {
            let seated = places.given_a_session("osprey", harbour);
            (seated, places.began("osprey", harbour))
        };
        let asking = places.state.join("asking").join("osprey").join(harbour);

        // By hand: with the mark the carry made kept for good, this
        // leg fails.
        assert_eq!(asked(), Ok(true));
        assert_eq!(stands(), (true, true), "seated as one that began it too");
        assert_eq!(
            fs::read_to_string(&asking).ok().as_deref(),
            Some("tern\nbegan it for this carry\n"),
            "and the carry's mark as asked says, on its second line, that it made that one"
        );
        let said = after(Owed::Nowhere);
        assert_eq!(
            stands(),
            (false, false),
            "no session started there, so the mark this carry made goes with the \
             seat it takes back: {said}"
        );

        // By hand: with the mark taken whatever the carry came to,
        // this leg fails.
        assert_eq!(asked(), Ok(true));
        let said = after(Owed::Landed);
        assert_eq!(
            stands(),
            (true, true),
            "a session may have started there, so both stand: {said}"
        );

        // By hand: with whatever mark stands read as this carry's,
        // this leg fails.
        places.take_back("osprey", harbour).expect("taken back");
        assert_eq!(asked(), Ok(true));
        let said = after(Owed::Nowhere);
        assert_eq!(
            stands(),
            (false, true),
            "a mark that stood before this carry asked isn't its to take: {said}"
        );

        // By hand: with the marks an ask made left where its seat
        // couldn't be given, this leg fails.
        let begun = places.state.join("begun").join("osprey").join(harbour);
        fs::remove_file(&begun).expect("as if it never began it");
        let given = places.state.join("given");
        fs::remove_dir_all(&given).expect("the gifts taken away");
        fs::write(&given, "").expect("a file where the gifts go");
        let refused = asked();
        assert!(
            refused.is_err() && !begun.exists() && !asking.exists(),
            "a seat that can't be marked refuses the carry, and leaves no mark of \
             one asked or of a room beginning the quest: {refused:?}"
        );

        // By hand: with a begun mark that stood before the ask taken
        // where its seat couldn't be given, this leg fails.
        fs::create_dir_all(begun.parent().expect("its folder")).expect("made");
        fs::write(&begun, "").expect("as if it began it before");
        let refused = asked();
        assert!(
            refused.is_err() && begun.exists(),
            "a mark that stood before the ask stays where the seat can't be marked: \
             {refused:?}"
        );

        // By hand: with the seat given before the carry is marked as
        // asked, this leg fails.
        fs::remove_file(&begun).expect("as if it never began it");
        fs::remove_file(&given).expect("the gifts' folder may be made again");
        let marks = places.state.join("asking");
        let _ = fs::remove_dir_all(&marks);
        fs::write(&marks, "").expect("a file where the marks go");
        let refused = asked();
        assert!(
            refused.is_err() && !places.given("osprey", harbour) && !begun.exists(),
            "the carry is marked as asked before anything else, so one that can't \
             be gives no seat and marks no room as beginning the quest: {refused:?}"
        );
    }

    // Council 000013 of 6 December: the folder a machine's marks lay
    // in was taken away once empty, holding nothing that another
    // carry's ask to that machine holds, so an ask that had just made
    // the folder found it gone as it wrote its mark and was refused.
    #[test]
    fn the_folders_a_carrys_marks_lay_in_stay_once_they_are_empty() {
        use super::{Owed, session_for_asked, settled};
        let dir = tempfile::tempdir().expect("places");
        let (places, machine) = harbour_a_worker_began(dir.path());
        let harbour = "QEST-20261115-HARBOR";
        assert_eq!(
            session_for_asked(&places, (harbour, "tern"), &machine, &Guarded::of(&[])),
            Ok(true)
        );
        let said = settled(&places, (harbour, "tern"), "osprey", (Owed::Nowhere, true));
        let asking = places.state.join("asking").join("osprey");
        let begun = places.state.join("begun").join("osprey");
        let marked = (asking.join(harbour).exists(), begun.join(harbour).exists());
        assert_eq!(
            (marked, asking.is_dir(), begun.is_dir()),
            ((false, false), true, true),
            "both marks go and both folders stay, for the next ask to write in: {said:?}"
        );
    }

    // A row #1195 left: nothing held the seat's mark between the
    // refusal's look at it and the taking, so a gift a person made in
    // that moment went with the carry's seat. The marks in `given`
    // are written and taken under one lock now, which each of these
    // must have to go on.
    #[test]
    fn a_carry_asked_takes_back_its_session_only_holding_the_gifts_as_a_persons_word_does() {
        use super::{Owed, session_after, session_for_asked};
        let dir = tempfile::tempdir().expect("places");
        let (places, machine) = harbour_a_worker_began(dir.path());
        let harbour = "QEST-20261115-HARBOR";
        let gave = session_for_asked(&places, (harbour, "tern"), &machine, &Guarded::of(&[]));
        assert_eq!(gave, Ok(true), "the carry's seat is given");
        let lock = places.state.join("given.lock");
        let held = fs::OpenOptions::new().create(true).append(true).open(&lock);
        drop(held.expect("the lock is there"));
        let mode = |mode| {
            fs::set_permissions(&lock, fs::Permissions::from_mode(mode)).expect("its mode set");
        };
        mode(0o000);
        if fs::File::open(&lock).is_ok() {
            mode(0o644);
            eprintln!("skipped: a file locked 0o000 is opened here, as it is by root");
            return;
        }
        let said = session_after(&places, (harbour, "tern"), "osprey", Owed::Nowhere);
        let by_hand = [
            places.give_a_session("osprey", harbour),
            places.give_to_write("osprey", harbour),
            places.give("osprey", harbour),
            places.give_attachments("osprey", harbour),
            places.take_back("osprey", harbour),
        ];
        mode(0o644);
        // By hand: with the seat taken on a look nothing holds, this
        // leg fails.
        assert!(
            places.given_a_session_for_a_carry("osprey", harbour)
                && said.contains("couldn't be taken back")
                && said.contains("`mycelium unshare QEST-20261115-HARBOR --from osprey`"),
            "the look and the taking are made holding the gifts, so where they can't \
             be held the seat is left, and the person is told: {said}"
        );
        // By hand: with a person's word writing a mark unheld, this
        // leg fails.
        assert!(
            by_hand.iter().all(Result::is_err),
            "each word of a person's that writes or takes a mark holds them too, so \
             none comes between that look and the taking: {by_hand:?}"
        );
    }

    // Council 000013 of 6 December: the test above holds only that
    // each word opens the lock, which a build that never locked it
    // passed, as did one that looked at the seat before it held the
    // gifts; and each word waited without bound on gifts another
    // held, the node's with a quest's ledger and its asks held.
    #[test]
    fn gifts_another_holds_are_waited_on_a_while_and_no_mark_is_made_or_taken_meanwhile() {
        use rustix::fs::{FlockOperation, flock};

        use super::{Owed, session_after, session_for_asked};
        let dir = tempfile::tempdir().expect("places");
        let (places, machine) = harbour_a_worker_began(dir.path());
        let harbour = "QEST-20261115-HARBOR";
        let gave = session_for_asked(&places, (harbour, "tern"), &machine, &Guarded::of(&[]));
        assert_eq!(gave, Ok(true), "the carry's seat is given");
        let lock = fs::File::open(places.state.join("given.lock")).expect("the lock is there");
        flock(&lock, FlockOperation::LockExclusive).expect("held as by another");
        let (tell, told) = std::sync::mpsc::channel();
        let there = places.clone();
        let waits = std::thread::spawn(move || {
            crate::share::exchange::gifts_wait_here(Duration::from_millis(50));
            let began = std::time::Instant::now();
            let said = session_after(&there, (harbour, "tern"), "osprey", Owed::Nowhere);
            let waited = began.elapsed();
            let by_hand = [
                there.give_a_session("osprey", harbour).is_err(),
                there.give_to_write("osprey", harbour).is_err(),
                there.give("osprey", harbour).is_err(),
                there.give_attachments("osprey", harbour).is_err(),
                there.take_back("osprey", harbour).is_err(),
                there.offer_to("osprey", harbour, &[]).is_err(),
                there.session_for_a_carry("plover", harbour).is_err(),
            ];
            let _ = tell.send((said, by_hand, waited));
        });
        // By hand: with the gifts waited on without bound, this leg
        // fails.
        let (said, by_hand, waited) = told
            .recv_timeout(Duration::from_secs(20))
            .expect("each gives up in a while where another holds the gifts");
        waits.join().expect("it ends");
        // By hand: with gifts another holds given up on at the first
        // look, this leg fails.
        assert!(
            waited >= Duration::from_millis(50),
            "gifts another holds are waited on for the while set: {waited:?}"
        );
        // By hand: with the lock opened and never held, these legs
        // fail.
        assert!(
            places.given_a_session_for_a_carry("osprey", harbour)
                && said.contains("couldn't be taken back")
                && said.contains("`mycelium unshare QEST-20261115-HARBOR --from osprey`"),
            "the seat is taken only holding the gifts, so while another holds them \
             it is left, and the person is told: {said}"
        );
        assert_eq!(
            by_hand, [true; 7],
            "nor does a word of a person's, or a carry's seat, mark anything meanwhile"
        );
        drop(lock);

        // By hand: with the seat taken on the look made before the
        // gifts are held, this leg fails.
        places.give_a_session("osprey", harbour).expect("by hand");
        let taken = places.take_back_a_carrys("osprey", harbour).ok();
        assert!(
            taken == Some(false) && places.given_a_session("osprey", harbour),
            "a seat a person gave is looked at once more holding the gifts, and left"
        );
    }

    // Council 000013 of 6 December: a node that started on a carry
    // it had no answer to took the carry's mark away without a word
    // of the mark that carry made of the room as beginning the quest
    // too, which nothing then said was the carry's.
    #[test]
    fn a_node_started_on_a_carry_says_the_begun_mark_that_carry_left() {
        use super::{asked_as_stopped, session_for_asked};
        let dir = tempfile::tempdir().expect("places");
        let (places, machine) = harbour_a_worker_began(dir.path());
        let harbour = "QEST-20261115-HARBOR";
        let left = || {
            let said = crate::lines::said().into_iter();
            said.filter(|line| line.contains("stays marked as one that began"))
                .collect::<Vec<_>>()
        };

        // By hand: with the carry's mark taken away unsaid, this leg
        // fails.
        assert_eq!(
            session_for_asked(&places, (harbour, "tern"), &machine, &Guarded::of(&[])),
            Ok(true)
        );
        asked_as_stopped(&places);
        let said = left();
        assert!(
            said.len() == 1
                && said[0].contains("osprey")
                && said[0].contains(harbour)
                && places.began("osprey", harbour),
            "the mark the carry made is left, and the log says so once: {said:?}"
        );
        asked_as_stopped(&places);
        assert_eq!(left().len(), 1, "once, the carry's mark being gone");

        // By hand: with a begun mark that stood before the ask said
        // as the carry's, this leg fails.
        places.take_back("osprey", harbour).expect("taken back");
        assert_eq!(
            session_for_asked(&places, (harbour, "tern"), &machine, &Guarded::of(&[])),
            Ok(true)
        );
        asked_as_stopped(&places);
        assert_eq!(
            left().len(),
            1,
            "one that stood before the ask isn't spoken of"
        );

        // By hand: with the carry's mark said to stay though it is
        // gone, this leg fails.
        places.take_back("osprey", harbour).expect("taken back");
        places.began_no_more("osprey", harbour).expect("taken away");
        assert_eq!(
            session_for_asked(&places, (harbour, "tern"), &machine, &Guarded::of(&[])),
            Ok(true)
        );
        assert!(places.began("osprey", harbour), "the carry marks it again");
        places.began_no_more("osprey", harbour).expect("taken away");
        asked_as_stopped(&places);
        assert_eq!(
            left().len(),
            1,
            "a mark since taken away isn't said to stay"
        );
    }

    // Council 000002 of 6 December: a ledger's file alone read as a
    // quest shared here, so one a person stopped, or one kept only as
    // the quest above another, was seated though no worker's link is
    // served it; and a seat lets a room ask home's handover of the
    // quest by name, with none of the look for secrets a carry made
    // from here gives a worker.
    #[test]
    fn a_carry_asked_seats_no_quest_stopped_kept_as_one_above_or_handing_over_a_secret() {
        use super::{Places, session_for_asked};
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let machine = facts::Machine {
            worker: true,
            held_for: facts::HeldFor::Agents,
            ..facts::measure("osprey", &facts::Sources::nowhere())
        };
        let shared = |quest: &str| {
            fs::create_dir_all(places.record(quest)).expect("its record");
            places.offer(quest, &[]).expect("shared from here");
        };
        // The carry is asked whatever the seat comes to.
        let seated = |of: &str| {
            session_for_asked(&places, (of, "tern"), &machine, &Guarded::of(&[])).expect("asked");
            places.given("osprey", of)
        };
        let anchor = "QEST-20261115-ANCHOR";
        let beacon = "QEST-20261115-BEACON";
        let harbour = "QEST-20261115-HARBOR";
        let lagoon = "QEST-20261115-LAGOON";

        // A stop cut short between its mark and its ledger's going.
        shared(anchor);
        let stopped = places
            .state
            .join("shared")
            .join(format!("{anchor}.unshared"));
        fs::write(stopped, "").expect("a person's stop");
        assert!(
            !seated(anchor),
            "a quest a person stopped sharing here is served to no link, whatever \
             ledger of it is left, so no seat is given on it"
        );

        shared(beacon);
        let mut held = places.ledgers().hold(beacon).expect("held");
        held.ledger.above = true;
        held.keep().expect("kept as the quest above another");
        drop(held);
        assert!(
            !seated(beacon),
            "a quest shared here only for the quests under it is withheld from every \
             worker's link, so a seat on it would bring nothing home"
        );

        shared(harbour);
        let handover = places.scratch.join(harbour).join("handover/skiff");
        fs::create_dir_all(&handover).expect("a handover");
        fs::write(handover.join("id_ed25519"), "").expect("a key");
        assert!(
            !seated(harbour),
            "a machine seated on a quest may ask this one's handover of it by name, \
             so none is seated while a file there names a secret"
        );
        // Only the handover is shared unasked for, as a carry made
        // from here looks through it alone. By hand: with the quest's
        // whole scratch looked through, this leg fails.
        fs::remove_file(handover.join("id_ed25519")).expect("taken out");
        fs::write(places.scratch.join(harbour).join("token"), "").expect("beside");
        assert!(
            seated(harbour) && places.given_a_session("osprey", harbour),
            "with the secret taken out of the handover, the next ask seats it"
        );

        // Deeper than a handover is looked into, so it can't be told.
        shared(lagoon);
        let deep = "d/".repeat(18);
        let unread = places.scratch.join(lagoon).join("handover").join(deep);
        fs::create_dir_all(unread).expect("a handover too deep");
        assert!(
            !seated(lagoon),
            "nor while its handover can't be told free of secrets"
        );

        let said = crate::lines::said();
        let says = |all: [&str; 2]| {
            said.iter().any(|line| {
                line.contains("osprey is given no seat on")
                    && all.iter().all(|part| line.contains(part))
            })
        };
        assert!(
            says([anchor, "a person stopped sharing it here"])
                && says([beacon, "only for the quests under it"])
                && says([
                    harbour,
                    "id_ed25519 in its handover here names a secret, which a machine given a \
                     session on it could ask for by name",
                ])
                && says([lagoon, "can't be told free of secrets"]),
            "the log says why each seat is withheld: {said:?}"
        );
    }

    // 8855BD77's council (23 November): hands made once the session was
    // told passed over a refusal it wrote before they were made.
    #[test]
    fn hands_made_after_the_session_was_told_read_its_refusal_since() {
        use super::{Hands, Places, Through};
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261115-HARBOR";
        let host = rustix::system::uname()
            .nodename()
            .to_string_lossy()
            .into_owned();
        let at = handover(&places.scratch, quest, &host);
        fs::create_dir_all(&at).expect("a handover");
        // Told a minute ago, it refused a second ago, before the hands.
        let told = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(60);
        let refused_at = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(1);
        let refusal = at.join("s-quick.refused.json");
        fs::write(
            &refusal,
            format!(r#"{{"session": "s-quick", "why": "it holds a lease", "at": "{refused_at}"}}"#),
        )
        .expect("a refusal");
        fs::File::options()
            .write(true)
            .open(&refusal)
            .and_then(|file| file.set_modified(SystemTime::from(refused_at)))
            .expect("dated as it was written");
        let made = || {
            Through::new(
                dir.path().join("work.sock"),
                places.clone(),
                quest,
                Duration::from_secs(1),
            )
        };
        assert_eq!(
            made().refused().expect("read"),
            Vec::<Refused>::new(),
            "hands dated as they're made pass it over"
        );
        assert_eq!(
            made().since(told).refused().expect("read"),
            [Refused {
                session: "s-quick".to_owned(),
                why: "it holds a lease".to_owned(),
            }],
            "dated from when the session was told, they read it"
        );
    }

    // A run of the 356th main (7 December): a file's change time is
    // stamped from the kernel's tick, up to a tick behind the clock a
    // carry's start is read from, so a refusal written within that tick
    // was passed over at every look and its carry waited out its hour.
    #[test]
    fn a_refusal_stamped_a_tick_behind_the_clock_is_still_this_carrys() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let path = handover.join("s-quick.refused.json");
        fs::write(
            &path,
            r#"{"session": "s-quick", "why": "a lease", "at": "2026-11-15T16:00:00.0002Z"}"#,
        )
        .expect("a refusal");
        fs::File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(SystemTime::from(began) - Duration::from_millis(1)))
            .expect("stamped a tick behind the clock");
        assert_eq!(
            refusals(handover, began).expect("read"),
            [Refused {
                session: "s-quick".to_owned(),
                why: "a lease".to_owned(),
            }],
            "it says a time since the carry began, so it is this carry's"
        );
        assert_eq!(
            refused(
                handover,
                "s-quick",
                began,
                &Unreadable::default(),
                |error| { panic!("its refusal reads: {error}") }
            ),
            Some("a lease".to_owned()),
            "and whoever asks how the carry stands reads it so too"
        );
    }

    #[test]
    fn what_an_earlier_carry_left_is_not_this_carrys_however_lately_it_changed() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let stamped = |path: &Path, before: Duration| {
            fs::File::options()
                .write(true)
                .open(path)
                .and_then(|file| file.set_modified(SystemTime::from(began) - before))
                .expect("stamped before the carry");
        };
        let read = |session: &str| {
            refused(handover, session, began, &Unreadable::default(), |error| {
                panic!("{session}'s refusal was read: {error}")
            })
        };
        // Changed a tick before, and saying a time before the carry.
        let earlier = handover.join("s-earlier.refused.json");
        fs::write(
            &earlier,
            r#"{"session": "s-earlier", "why": "a lease", "at": "2026-11-15T15:59:59.9995Z"}"#,
        )
        .expect("an earlier refusal");
        stamped(&earlier, Duration::from_millis(1));
        assert_eq!(
            (refusals(handover, began).expect("read"), read("s-earlier")),
            (Vec::new(), None),
            "the time it says is before this carry, so it is an earlier one's"
        );
        // Changed three seconds before, and naming another session.
        let odd = handover.join("s-odd.refused.json");
        fs::write(
            &odd,
            r#"{"session": "s-other", "why": "a lease", "at": "2026-11-15T16:00:01Z"}"#,
        )
        .expect("another's name");
        stamped(&odd, Duration::from_secs(3));
        assert_eq!(
            (refusals(handover, began).expect("read"), read("s-odd")),
            (Vec::new(), None),
            "one changed well before is passed over unread, so it stops no carry"
        );
    }

    /// Writes `session`'s refusal in `handover`, naming `names` and
    /// saying the time `at`, its file changed `before` a carry begun at
    /// 16:00 on 15 November.
    fn refusal_stamped(
        handover: &Path,
        session: &str,
        (names, at): (&str, &str),
        before: Duration,
    ) {
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let path = handover.join(format!("{session}.refused.json"));
        fs::write(
            &path,
            format!(r#"{{"session": "{names}", "why": "a lease", "at": "{at}"}}"#),
        )
        .expect("a refusal");
        fs::File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(SystemTime::from(began) - before))
            .expect("stamped before the carry");
    }

    // The round on reading a refusal stamped behind the clock (7
    // December): within the two seconds a file naming another session
    // stopped the carry whatever time it said, so a carry stopped by
    // one and ordered again at once was stopped by what the first left.
    #[test]
    fn what_an_earlier_carry_left_stops_no_carry_though_it_names_another_session() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let said_before = ("s-other", "2026-11-15T15:59:59Z");
        refusal_stamped(handover, "s-odd", said_before, Duration::from_secs(1));
        assert_eq!(
            refusals(handover, began),
            Ok(Vec::new()),
            "it says a time before this carry, so it is an earlier one's, whoever it names"
        );
        assert_eq!(
            refused(handover, "s-odd", began, &Unreadable::default(), |error| {
                panic!("an earlier carry's is said as this one's: {error}")
            }),
            None,
            "and whoever asks how the carry stands reads none of it"
        );
    }

    #[test]
    fn a_refusal_naming_another_session_since_the_carry_stops_it_though_stamped_behind() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let said_since = ("s-other", "2026-11-15T16:00:00.0002Z");
        refusal_stamped(handover, "s-odd", said_since, Duration::from_millis(1));
        let stopped = refusals(handover, began).expect_err("whose it is can't be told");
        assert!(stopped.contains("names s-other"), "it says why: {stopped}");
        let mut heard = None;
        assert_eq!(
            refused(handover, "s-odd", began, &Unreadable::default(), |error| {
                heard = Some(error.to_owned());
            })
            .as_deref(),
            Some(UNREADABLE_REFUSAL),
            "and the carry stands refused, as one changed since leaves it"
        );
        assert_eq!(heard, Some(stopped), "the reader's error handed on");
    }

    #[test]
    fn a_refusal_is_read_two_whole_seconds_behind_the_clock_and_no_further() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let read = |session: &str| {
            refused(handover, session, began, &Unreadable::default(), |error| {
                panic!("{session}'s refusal was read: {error}")
            })
        };
        // A folder keeping whole seconds, or two, stamps so far behind.
        let said_since = "2026-11-15T16:00:00.5Z";
        refusal_stamped(
            handover,
            "s-two",
            ("s-two", said_since),
            Duration::from_secs(2),
        );
        refusal_stamped(
            handover,
            "s-three",
            ("s-three", said_since),
            Duration::from_secs(3),
        );
        assert_eq!(
            refusals(handover, began).expect("read"),
            [Refused {
                session: "s-two".to_owned(),
                why: "a lease".to_owned(),
            }],
            "one stamped two seconds behind is read, and one a second more is not"
        );
        assert_eq!(
            (read("s-two"), read("s-three")),
            (Some("a lease".to_owned()), None),
            "as it is by whoever asks how the carry stands"
        );
    }

    // The round on weighing a stale refusal's time first (7 December),
    // and two hand mutants that lived: every refusal naming another
    // session that changed since a carry began said a time since, so
    // nothing held that one saying a time before stops it all the
    // same, nor the edge where its change time is the start itself.
    #[test]
    fn a_refusal_naming_another_session_changed_at_the_start_stops_it_whatever_time_it_says() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let said_before = ("s-other", "2026-11-15T15:59:59Z");
        refusal_stamped(handover, "s-odd", said_before, Duration::ZERO);
        let stopped = refusals(handover, began).expect_err("whose it is can't be told");
        assert!(stopped.contains("names s-other"), "it says why: {stopped}");
        let mut heard = None;
        assert_eq!(
            refused(handover, "s-odd", began, &Unreadable::default(), |error| {
                heard = Some(error.to_owned());
            })
            .as_deref(),
            Some(UNREADABLE_REFUSAL),
            "and the carry stands refused: its change time makes it this carry's"
        );
        assert_eq!(heard, Some(stopped), "the reader's error handed on");
    }

    // The same round: the two seconds were held from above at three
    // alone, so any slack up to three passed.
    #[test]
    fn a_refusal_stamped_a_millisecond_past_two_seconds_behind_is_not_read() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        // A folder keeping whole seconds stamps it three behind.
        let said_since = ("s-over", "2026-11-15T16:00:00.5Z");
        refusal_stamped(handover, "s-over", said_since, Duration::from_millis(2001));
        assert_eq!(
            refusals(handover, began),
            Ok(Vec::new()),
            "it changed further behind than a stamp may be"
        );
        assert_eq!(
            refused(handover, "s-over", began, &Unreadable::default(), |error| {
                panic!("it was read: {error}")
            }),
            None,
            "as whoever asks how the carry stands finds it"
        );
    }

    /// Stamps the file at `path` as changed when a carry begun at 16:00
    /// on 15 November began.
    fn stamped_at_the_start(path: &Path) {
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        fs::File::options()
            .write(true)
            .open(path)
            .and_then(|file| file.set_modified(SystemTime::from(began)))
            .expect("stamped at the start");
    }

    // The round on saying an earlier carry's refusal once (7 December):
    // a refusal was read by its name, through a link, waiting on a pipe
    // and however long, where the done file beside it is opened so that
    // nothing left at its name holds a carry or floods it. The handover
    // is the sessions' to write, so a pipe at a refusal's name held the
    // hands at every look and the node at every judgement.
    #[test]
    fn a_pipe_at_a_refusals_name_holds_no_carry() {
        let handover = tempfile::tempdir().expect("a handover");
        let at = handover.path().to_path_buf();
        // The pipe is stamped by the clock as it is made, so it reads
        // as changed since whatever that clock says.
        let began = jiff::Timestamp::UNIX_EPOCH;
        let pipe = at.join("s-pipe.refused.json");
        let made = std::process::Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "a pipe");
        let (saying, said) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let hands = refusals(&at, began);
            let node = refused(&at, "s-pipe", began, &Unreadable::default(), |_| {});
            let _ = saying.send((hands, node));
        });
        let read = said.recv_timeout(Duration::from_secs(20));
        // The first reader held opening the pipe is let go; the second,
        // held too where both wait, ends with the tests' process.
        let flags = rustix::fs::OFlags::WRONLY | rustix::fs::OFlags::NONBLOCK;
        drop(rustix::fs::open(&pipe, flags, rustix::fs::Mode::empty()));
        assert_eq!(
            read,
            Ok((Ok(Vec::new()), None)),
            "neither reader waits on it, and it stops no carry"
        );
    }

    // The same round: a link at a refusal's name was read through, so
    // a file anywhere the reader may read could stand as a refusal.
    #[test]
    fn a_link_at_a_refusals_name_is_not_read_through() {
        let dir = tempfile::tempdir().expect("a folder");
        let handover = dir.path().join("handover");
        fs::create_dir(&handover).expect("a handover");
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let elsewhere = dir.path().join("elsewhere.json");
        let since = r#"{"session": "s-odd", "why": "a lease", "at": "2026-11-15T16:00:01Z"}"#;
        fs::write(&elsewhere, since).expect("a refusal elsewhere");
        stamped_at_the_start(&elsewhere);
        std::os::unix::fs::symlink(&elsewhere, handover.join("s-odd.refused.json"))
            .expect("linked");
        assert_eq!(
            refusals(&handover, began),
            Ok(Vec::new()),
            "the hands read nothing through it"
        );
        assert_eq!(
            refused(&handover, "s-odd", began, &Unreadable::default(), |error| {
                panic!("it was read: {error}")
            }),
            None,
            "nor does whoever asks how the carry stands"
        );
    }

    // The same round: nothing bounded what was read of a refusal. One
    // longer than is read of a done file is a session's all the same,
    // which meant something by it, so it stops the carry and is said.
    #[test]
    fn a_refusal_longer_than_is_read_of_one_stops_the_carry_unread() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let why = "x".repeat(usize::try_from(super::DONE_LARGEST).expect("it fits"));
        let long = handover.join("s-long.refused.json");
        fs::write(
            &long,
            format!(r#"{{"session": "s-long", "why": "{why}", "at": "2026-11-15T16:00:01Z"}}"#),
        )
        .expect("a long refusal");
        stamped_at_the_start(&long);
        let stopped = refusals(handover, began).expect_err("it is read by nobody");
        assert!(
            stopped.starts_with(&long.display().to_string()) && stopped.len() < 400,
            "it names the file, and quotes nothing of it: {}",
            stopped.len()
        );
        let mut heard = None;
        assert_eq!(
            refused(handover, "s-long", began, &Unreadable::default(), |error| {
                heard = Some(error.to_owned());
            })
            .as_deref(),
            Some(UNREADABLE_REFUSAL),
            "and the carry stands refused"
        );
        assert_eq!(heard, Some(stopped), "the reader's error handed on");
    }

    // The same round: the session a refusal names is its writer's
    // words, and was quoted whole and as it stood, where what a done
    // file says of its session is escaped and cut.
    #[test]
    fn the_session_a_refusal_names_is_quoted_escaped_and_cut() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        // As JSON writes an escape character, then a name of 4,096.
        let names = format!(r"s\u001b[2J{}", "x".repeat(4096));
        let said_since = (names.as_str(), "2026-11-15T16:00:01Z");
        refusal_stamped(handover, "s-odd", said_since, Duration::ZERO);
        let stopped = refusals(handover, began).expect_err("whose it is can't be told");
        assert!(
            stopped.contains("names s") && !stopped.contains('\u{1b}'),
            "it says whom it names, with no character a terminal obeys: {stopped:?}"
        );
        let quoted = stopped
            .split_once("names ")
            .and_then(|(_, after)| after.split_once(", not its own session"))
            .map_or(usize::MAX, |(name, _)| name.chars().count());
        assert!(
            quoted <= super::STRAY_NAMED + 3,
            "and no more of the name than a session's id is long: {quoted}"
        );
    }

    // The same round, and a hand mutant that lived: no refusal said a
    // time equal to its carry's start, so nothing held which side of
    // it the start itself falls on.
    #[test]
    fn a_refusal_saying_the_very_start_is_this_carrys() {
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let (at_the_start, behind) = ("2026-11-15T16:00:00Z", Duration::from_millis(1));
        let anothers = tempfile::tempdir().expect("a handover");
        let anothers = anothers.path();
        refusal_stamped(anothers, "s-odd", ("s-other", at_the_start), behind);
        let stopped = refusals(anothers, began).expect_err("whose it is can't be told");
        assert!(stopped.contains("names s-other"), "it says why: {stopped}");
        assert_eq!(
            refused(anothers, "s-odd", began, &Unreadable::default(), |_| {}).as_deref(),
            Some(UNREADABLE_REFUSAL),
            "one naming another session stops the carry, stamped behind though it is"
        );
        let own = tempfile::tempdir().expect("a handover");
        let own = own.path();
        refusal_stamped(own, "s-own", ("s-own", at_the_start), behind);
        assert_eq!(
            refusals(own, began),
            Ok(vec![Refused {
                session: "s-own".to_owned(),
                why: "a lease".to_owned()
            }]),
            "and its session's own gives its reason"
        );
        assert_eq!(
            refused(own, "s-own", began, &Unreadable::default(), |error| {
                panic!("it was read as another's: {error}")
            })
            .as_deref(),
            Some("a lease"),
            "to whoever asks how the carry stands too"
        );
    }

    // The same round: nothing held that a refusal caught unfinished, or
    // read as its session's own though an earlier carry's, lets go of
    // what was said of it, so an outage after it is said again.
    #[test]
    fn a_refusal_read_unfinished_or_as_its_own_is_let_go_so_a_later_outage_is_said() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let path = handover.join("s-odd.refused.json");
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = || {
            refused(handover, "s-odd", began, &unreadable, |error| {
                heard.borrow_mut().push(error.to_owned());
            })
        };
        let anothers = || {
            let said_since = ("s-other", "2026-11-15T16:00:01Z");
            refusal_stamped(handover, "s-odd", said_since, Duration::ZERO);
            assert_eq!(read().as_deref(), Some(UNREADABLE_REFUSAL), "it stops it");
        };
        anothers();
        fs::write(&path, "{").expect("caught half written");
        stamped_at_the_start(&path);
        assert_eq!(read(), None, "unfinished, it stops nothing");
        anothers();
        assert_eq!(heard.borrow().len(), 2, "said again: {heard:?}");
        // Its own, stamped behind and saying a time before the start.
        let said_before = ("s-odd", "2026-11-15T15:59:59Z");
        refusal_stamped(handover, "s-odd", said_before, Duration::from_secs(1));
        assert_eq!(read(), None, "its own of an earlier carry stops nothing");
        anothers();
        assert_eq!(heard.borrow().len(), 3, "and again: {heard:?}");
    }

    // The same round: what is held of a refusal is its error's words,
    // so one written again naming the same other session is the outage
    // already said, though a later carry is the one it now stops.
    #[test]
    fn a_refusal_written_again_naming_the_same_session_is_said_no_more_while_held() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let first: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let second = first + jiff::SignedDuration::from_secs(1);
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = |since| {
            refused(handover, "s-odd", since, &unreadable, |error| {
                heard.borrow_mut().push(error.to_owned());
            })
        };
        let said_between = ("s-other", "2026-11-15T16:00:00.5Z");
        refusal_stamped(handover, "s-odd", said_between, Duration::ZERO);
        assert_eq!(read(first).as_deref(), Some(UNREADABLE_REFUSAL));
        assert_eq!(read(second), None, "an earlier carry's to the second");
        // Written again as the second carry began, saying a time since.
        let path = handover.join("s-odd.refused.json");
        let again = r#"{"session": "s-other", "why": "a lease", "at": "2026-11-15T16:00:01.5Z"}"#;
        fs::write(&path, again).expect("written again");
        fs::File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(SystemTime::from(second)))
            .expect("stamped as the second began");
        assert_eq!(
            read(second).as_deref(),
            Some(UNREADABLE_REFUSAL),
            "it stops the second"
        );
        assert_eq!(heard.borrow().len(), 1, "in words said already: {heard:?}");
    }

    #[test]
    fn a_session_is_seen_refusing_or_leaving_only_since_the_carry() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let before: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let refused = |handover: &Path, session: &str, since| {
            refused(handover, session, since, &Unreadable::default(), |error| {
                panic!("{session}'s refusal was read: {error}")
            })
        };
        assert_eq!(
            (
                refused(handover, "s-since", before),
                left(handover, "s-done", before)
            ),
            (None, false),
            "nothing written, nothing seen"
        );
        fs::write(
            handover.join("s-since.refused.json"),
            r#"{"session": "s-since", "why": "it holds a lease", "at": "2026-11-15T16:00:01Z"}"#,
        )
        .expect("a refusal");
        write_done(handover, "s-done");
        assert_eq!(
            refused(handover, "s-since", before),
            Some("it holds a lease".to_owned()),
            "its refusal since"
        );
        assert_eq!(
            refused(handover, "s-done", before),
            None,
            "another's refusal isn't its"
        );
        fs::write(
            handover.join("s-odd.refused.json"),
            r#"{"session": "s-since", "why": "a lease", "at": "2026-11-15T16:00:02Z"}"#,
        )
        .expect("another's name");
        let mut heard = None;
        assert_eq!(
            super::refused(handover, "s-odd", before, &Unreadable::default(), |error| {
                heard = Some(error.to_owned());
            })
            .as_deref(),
            Some(UNREADABLE_REFUSAL),
            "one that can't be told as its own says so plainly, with no path"
        );
        let heard = heard.expect("the reader's error is handed on");
        assert!(
            heard.contains(&handover.join("s-odd.refused.json").display().to_string()),
            "the reader's error names the file, so it can be found: {heard}"
        );
        assert!(left(handover, "s-done", before), "its done file since");
        assert!(
            !left(handover, "s-since", before),
            "another's done file isn't its"
        );
        let later = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(60);
        assert_eq!(
            (
                refused(handover, "s-since", later),
                left(handover, "s-done", later)
            ),
            (None, false),
            "neither counts for a carry ordered after"
        );
    }

    // PR 660's review, F9: a refusal that couldn't be read was said once
    // and never forgotten, so a later outage of it, after it had read,
    // went unsaid.
    #[test]
    fn an_unread_refusal_is_said_once_and_again_once_it_reads() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let before: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = || {
            refused(handover, "s-odd", before, &unreadable, |error| {
                heard.borrow_mut().push(error.to_owned());
            })
        };
        let path = handover.join("s-odd.refused.json");
        let another = r#"{"session": "s-since", "why": "a lease", "at": "2026-11-15T16:00:02Z"}"#;
        fs::write(&path, another).expect("another's name");
        read();
        read();
        assert_eq!(heard.borrow().len(), 1, "said once in a row: {heard:?}");
        fs::write(
            &path,
            r#"{"session": "s-odd", "why": "a lease", "at": "2026-11-15T16:00:02Z"}"#,
        )
        .expect("its own name");
        assert_eq!(read().as_deref(), Some("a lease"), "it reads");
        fs::write(&path, another).expect("another's name again");
        read();
        assert_eq!(heard.borrow().len(), 2, "said again: {heard:?}");
    }

    // #712's round (A): a carry asked since the refusal last changed
    // passed it over unread yet forgot its error, so a session carried
    // twice had one bad refusal said again at every judgement.
    #[test]
    fn a_refusal_passed_over_unread_is_not_said_again() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let before: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let after = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = |since| {
            refused(handover, "s-odd", since, &unreadable, |error| {
                heard.borrow_mut().push(error.to_owned());
            })
        };
        fs::write(
            handover.join("s-odd.refused.json"),
            r#"{"session": "s-since", "why": "a lease", "at": "2026-11-15T16:00:02Z"}"#,
        )
        .expect("another's name");
        for _ in 0..2 {
            read(before);
            assert_eq!(read(after), None, "changed before it was asked");
        }
        assert_eq!(heard.borrow().len(), 1, "said once: {heard:?}");
    }

    // The round on weighing a stale refusal's time first (7 December):
    // a carry that passed another's refusal over as an earlier carry's
    // forgot the error a carry kept beside it still held, so a session
    // carried twice within two seconds had it said again at every
    // judgement, as #712's round (A) found of one passed over unread.
    #[test]
    fn a_refusal_passed_over_as_an_earlier_carrys_is_not_said_again() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let first: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let second = first + jiff::SignedDuration::from_secs(1);
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = |since| {
            refused(handover, "s-odd", since, &unreadable, |error| {
                heard.borrow_mut().push(error.to_owned());
            })
        };
        // Written as the first carry began and saying a time between
        // the two: the first's by its time, an earlier one's to the
        // second.
        let said_between = ("s-other", "2026-11-15T16:00:00.5Z");
        refusal_stamped(handover, "s-odd", said_between, Duration::ZERO);
        for _ in 0..2 {
            assert_eq!(
                read(first).as_deref(),
                Some(UNREADABLE_REFUSAL),
                "it stops the first"
            );
            assert_eq!(
                read(second),
                None,
                "and is an earlier carry's to the second"
            );
        }
        assert_eq!(heard.borrow().len(), 1, "said once: {heard:?}");
    }

    // #712's second round (A): a refusal said unreadable, then mended and
    // judged only by carries asked since it changed, was never read again,
    // so its next outage, its error the same, went unsaid.
    #[test]
    fn a_refusal_mended_while_passed_over_is_said_again_when_it_breaks() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let before: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let after = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = |since| {
            refused(handover, "s-odd", since, &unreadable, |error| {
                heard.borrow_mut().push(error.to_owned());
            })
        };
        let path = handover.join("s-odd.refused.json");
        let another = r#"{"session": "s-since", "why": "a lease", "at": "2026-11-15T16:00:02Z"}"#;
        fs::write(&path, another).expect("another's name");
        read(before);
        fs::write(
            &path,
            r#"{"session": "s-odd", "why": "a lease", "at": "2026-11-15T16:00:02Z"}"#,
        )
        .expect("its own name");
        assert_eq!(read(after), None, "changed before it was asked");
        fs::write(&path, another).expect("another's name again");
        read(before);
        assert_eq!(heard.borrow().len(), 2, "said again: {heard:?}");
    }

    // #716's round (A): a refusal held unreadable and then gone was never
    // forgotten, since only one read as its own forgot it, so its outage
    // when it came back went unsaid.
    #[test]
    fn a_refusal_gone_while_passed_over_is_said_again_when_it_breaks() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let before: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let after = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = |since| {
            refused(handover, "s-odd", since, &unreadable, |error| {
                heard.borrow_mut().push(error.to_owned());
            })
        };
        let path = handover.join("s-odd.refused.json");
        let another = r#"{"session": "s-since", "why": "a lease", "at": "2026-11-15T16:00:02Z"}"#;
        fs::write(&path, another).expect("another's name");
        read(before);
        fs::remove_file(&path).expect("it goes");
        assert_eq!(read(after), None, "nothing is there");
        fs::write(&path, another).expect("another's name again");
        read(before);
        assert_eq!(heard.borrow().len(), 2, "said again: {heard:?}");
    }

    #[test]
    fn each_unreadable_refusal_is_said_once() {
        let unreadable = Unreadable::default();
        assert!(unreadable.first("one"), "a new error is said");
        assert!(!unreadable.first("one"), "the same error isn't said again");
        assert!(unreadable.first("another"), "another error is said");
    }

    #[test]
    fn an_error_is_said_again_once_what_it_was_about_read_again() {
        let unreadable = Unreadable::default();
        assert!(unreadable.first("carries: denied"), "a new error is said");
        assert!(unreadable.first("parks: denied"), "another is said");
        unreadable.read_again("carries");
        assert!(
            unreadable.first("carries: denied"),
            "the same error is said again once its record read"
        );
        assert!(
            !unreadable.first("parks: denied"),
            "one about another record isn't"
        );
    }

    #[test]
    fn the_answer_waits_afresh_whatever_the_close_spent() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::time::Instant;

        use super::{ANSWERED_WITHIN, Hands, Places, Through};
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let stopped = Arc::new(AtomicBool::new(false));
        // Hands whose close waited out all their patience.
        let mut hands = Through::new(
            dir.path().join("work.sock"),
            places,
            "QEST-20261115-HARBOR",
            Duration::ZERO,
        )
        .stopping(Arc::clone(&stopped));
        assert!(!hands.wait(), "the close has no look left");
        let before = Instant::now();
        hands.wait_afresh();
        let after = Instant::now();
        assert!(
            hands.until >= before + ANSWERED_WITHIN && hands.until <= after + ANSWERED_WITHIN,
            "the answer waits its own span from when it begins"
        );
        // Begun afresh as its quest moves, it never ends later than
        // the longest it waits in all, counted from its first.
        let most = hands.afresh_by.expect("kept from the first");
        assert!(
            most >= before + super::ANSWERED_AT_MOST && most <= after + super::ANSWERED_AT_MOST
        );
        let nearly = Instant::now() + Duration::from_secs(60);
        hands.afresh_by = Some(nearly);
        hands.wait_afresh();
        assert_eq!(hands.until, nearly, "the last of it is shorter");
        hands.wait_afresh();
        assert_eq!(hands.until, nearly, "and no later however often it moves");
        assert!(!hands.stopped(), "nor has anyone stopped");
        stopped.store(true, Ordering::Relaxed);
        assert!(
            !hands.wait() && hands.stopped(),
            "and no longer once whoever carries has stopped, which it says"
        );
    }

    #[test]
    fn a_quests_handover_is_its_machines_folder_in_the_scratch() {
        assert_eq!(
            handover(
                Path::new("/scratch"),
                "QEST-20261115-HARBOR",
                "lantern.local"
            ),
            Path::new("/scratch/QEST-20261115-HARBOR/handover/lantern"),
            "by its short hostname"
        );
    }

    #[test]
    fn a_handover_goes_by_the_short_hostname() {
        assert_eq!(short_host("lantern.local"), "lantern", "a Mac's");
        assert_eq!(short_host("skiff"), "skiff", "one with no dot");
        assert_eq!(short_host(".odd"), ".odd", "never an empty name");
    }

    #[test]
    fn pi_carry_failing_says_why_from_its_own_lines() {
        let output = concat!(
            "{\"kind\":\"tree\",\"path\":\"~/src/harbour\"}\n",
            "{\"kind\":\"failed\",\"why\":\"~/src/harbour has changes no commit holds\"}\n"
        );
        let failed = ExitStatus::from_raw(1 << 8);
        assert_eq!(
            failed_why(output.as_bytes(), b"node: warning", failed),
            "~/src/harbour has changes no commit holds",
            "its failed line, not its errors"
        );
        assert_eq!(
            failed_why(b"not a line\n", b"node: not found\n", failed),
            "node: not found",
            "its errors where it said nothing of its own"
        );
        // The why is cut to fit a line, so all it said is kept whole
        // beside the carry and the sentence ends by naming where (a
        // lead's row of 8 December 2026).
        let dir = tempfile::tempdir().expect("a temporary folder");
        let kept = dir.path().join("pi-carry.failed.txt");
        assert_eq!(
            rest_failed(dir.path(), output.as_bytes(), b"node: warning", failed),
            format!(
                "pi-carry failed: ~/src/harbour has changes no commit holds; all it said is \
                 kept in {}",
                kept.display()
            ),
            "why, then where the whole of it is"
        );
        assert_eq!(
            fs::read_to_string(&kept).expect("it is kept"),
            format!(
                "pi-carry: it exited 1.\nAll it printed:\n{output}\nAll its errors:\nnode: warning"
            ),
            "all it printed and all its errors, as it wrote them"
        );
        rest_failed(dir.path(), b"not a line\n", b"node: not found\n", failed);
        let whole = fs::read_to_string(&kept).expect("it is kept");
        assert!(
            whole.contains("node: not found") && !whole.contains("harbour"),
            "the next failure there replaces it, so it never grows: {whole}"
        );
        let said = rest_failed(&dir.path().join("gone"), b"", b"node: not found\n", failed);
        assert!(
            said.starts_with("pi-carry failed: node: not found; all it said couldn't be kept: "),
            "where it can't be kept the sentence says so: {said}"
        );
    }

    #[test]
    fn pi_carry_failing_silently_says_how_it_ended() {
        // 0FX11G's carry, 27 November: the node said only "pi-carry
        // failed: ", so nobody could tell which tree held it back.
        let output = concat!(
            "{\"kind\":\"tree\",\"path\":\"~/src/harbour\"}\n",
            "{\"kind\":\"done\",\"files\":[]}\n"
        );
        assert_eq!(
            failed_why(output.as_bytes(), b" \n", ExitStatus::from_raw(1 << 8)),
            "it exited 1, saying nothing of why; its last line was \
             {\"kind\":\"done\",\"files\":[]}",
            "its exit and the last it said, where it said no why"
        );
        assert_eq!(
            failed_why(b"", b"", ExitStatus::from_raw(9)),
            "it was ended by signal 9, saying nothing",
            "a signal, where it said nothing at all"
        );
    }

    /// What [`failed_why`] says before the last line it quotes, where
    /// `pi-carry` exited 1 saying no why.
    const QUOTING: &str = "it exited 1, saying nothing of why; its last line was ";

    #[test]
    fn pi_carry_failing_silently_quotes_its_last_line_escaped_and_cut() {
        let last = format!("\u{1b}[2J{}", "x".repeat(4000));
        let why = failed_why(last.as_bytes(), b"", ExitStatus::from_raw(1 << 8));
        assert!(
            !why.contains('\u{1b}'),
            "what it printed can't pass as the node's own words: {why:?}"
        );
        assert!(
            why.starts_with(&format!("{QUOTING}\\u{{1b}}[2J")),
            "escaped, not dropped: {why:?}"
        );
        assert_eq!(
            why.chars().count(),
            QUOTING.len() + LAST_SAID + "...".len(),
            "and cut, so one line can't swamp the node's log"
        );
        let quoted = |last: &str| {
            failed_why(last.as_bytes(), b"", ExitStatus::from_raw(1 << 8))
                .strip_prefix(QUOTING)
                .map(str::to_owned)
        };
        let whole = "x".repeat(LAST_SAID);
        assert_eq!(
            quoted(&whole),
            Some(whole.clone()),
            "a line of exactly {LAST_SAID} is kept whole"
        );
        assert_eq!(
            quoted(&format!("{whole}x")),
            Some(format!("{whole}...")),
            "and one a character longer is cut"
        );
    }

    #[test]
    fn pi_carry_failing_quotes_its_why_lines_escaped_and_cut() {
        let line = |why: &str| json!({"kind": "failed", "why": why}).to_string();
        let output = format!(
            "{}\n{}\n",
            line("~/src/harbour has changes\n\u{1b}]0;node: carried\u{7}"),
            line(&"y".repeat(4000)),
        );
        let why = failed_why(output.as_bytes(), b"", ExitStatus::from_raw(1 << 8));
        assert!(
            !why.contains(['\n', '\u{1b}', '\u{7}']),
            "what it said can't break the log's line or pass as the node's own: {why:?}"
        );
        assert!(
            why.starts_with("~/src/harbour has changes\\n\\u{1b}]0;node: carried\\u{7}; yyy"),
            "escaped, not dropped, and joined: {why:?}"
        );
        assert_eq!(
            why.strip_suffix("...").map(|cut| cut.chars().count()),
            Some(WHY_SAID),
            "and cut, so its lines can't swamp the node's log"
        );
    }

    #[test]
    fn pi_carry_failing_quotes_its_errors_escaped_and_cut() {
        let errors = format!("node: not found\n\u{1b}[2J{}\n", "z".repeat(4000));
        let why = failed_why(b"", errors.as_bytes(), ExitStatus::from_raw(1 << 8));
        assert!(
            !why.contains(['\n', '\u{1b}']),
            "what it wrote can't break the log's line or pass as the node's own: {why:?}"
        );
        assert!(
            why.starts_with("node: not found\\n\\u{1b}[2Jzzz"),
            "escaped, its newlines too, not dropped: {why:?}"
        );
        assert_eq!(
            why.chars().count(),
            ERRORS_SAID + "...".len(),
            "and cut, so its errors can't swamp the node's log"
        );
    }

    // Our round on #612 (2026-11-29, F51): the cut counted the escaped
    // text, so it could end inside an escape and leave a stray `\u{20`,
    // which reads as another one.
    #[test]
    fn a_cut_never_splits_an_escape() {
        let text = format!("{}\u{1b}{}", "x".repeat(LAST_SAID - 3), "x".repeat(10));
        assert_eq!(
            escaped_and_cut(&text, LAST_SAID),
            format!("{}...", "x".repeat(LAST_SAID - 3)),
            "an escape the cut would split is left out whole"
        );
        let text = format!(
            "{}\u{1b}{}\u{202e}{}",
            "a".repeat(8),
            "b".repeat(30),
            "c".repeat(8)
        );
        assert_eq!(
            escaped_and_cut_between(&text, 20),
            format!("{}...{}", "a".repeat(8), "c".repeat(8)),
            "at either cut"
        );
        let text = format!("{}\u{1b}", "x".repeat(LAST_SAID - 6));
        assert_eq!(
            escaped_and_cut(&text, LAST_SAID),
            format!("{}\\u{{1b}}", "x".repeat(LAST_SAID - 6)),
            "and one that fits is kept whole"
        );
    }

    // #700's round (B): a backslash went through as it was, so pi-carry
    // saying `\u{1b}` in words read in the log as an escape it never sent.
    #[test]
    fn a_backslash_pi_carry_said_is_quoted_so_it_reads_as_no_escape() {
        assert_eq!(
            escaped_and_cut(r"a \u{1b} b", LAST_SAID),
            r"a \\u{1b} b",
            "its backslash is doubled"
        );
        assert_eq!(
            escaped_and_cut("a \u{1b} b", LAST_SAID),
            r"a \u{1b} b",
            "while an escape the log makes keeps one"
        );
        let text = format!("{}\\", "x".repeat(LAST_SAID - 1));
        assert_eq!(
            escaped_and_cut(&text, LAST_SAID),
            format!("{}...", "x".repeat(LAST_SAID - 1)),
            "and a doubled backslash is cut whole"
        );
    }

    #[test]
    fn pi_carry_failing_quotes_the_start_and_end_of_its_errors() {
        // A trace says what ran first and the cause it failed on last.
        let errors = format!(
            "node: starting\n{}Error: ENOENT, no pi-carry\n",
            "    at frame\n".repeat(400)
        );
        let why = failed_why(b"", errors.as_bytes(), ExitStatus::from_raw(1 << 8));
        assert!(
            why.starts_with("node: starting\\n    at frame"),
            "its start: {why:?}"
        );
        assert!(
            why.ends_with("at frame\\nError: ENOENT, no pi-carry"),
            "and its end, where the cause is: {why:?}"
        );
        let (head, tail) = why.split_once("...").expect("marked where it was cut");
        assert_eq!(
            (head.chars().count(), tail.chars().count()),
            (ERRORS_SAID / 2, ERRORS_SAID - ERRORS_SAID / 2),
            "half of what it quotes from each end: {why:?}"
        );
    }

    #[test]
    fn pi_carry_failing_escapes_c1_controls_and_delete() {
        // U+009B is a terminal's one-character escape, as `\u{1b}[` is.
        let failed = ExitStatus::from_raw(1 << 8);
        let line = json!({"kind": "failed", "why": "harbour\u{9b}2J\u{7f}"}).to_string();
        assert_eq!(
            failed_why(line.as_bytes(), b"", failed),
            "harbour\\u{9b}2J\\u{7f}",
            "in its why"
        );
        assert_eq!(
            failed_why(b"", "node:\u{9b}2J\u{7f}".as_bytes(), failed),
            "node:\\u{9b}2J\\u{7f}",
            "and in its errors"
        );
    }

    #[test]
    fn pi_carry_failing_escapes_the_marks_that_reorder_a_line() {
        // Each turns or isolates the direction text runs in, so a why
        // holding one could show the node's own words in another order.
        use std::fmt::Write as _;

        let marks = [
            '\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}', '\u{2066}', '\u{2067}',
            '\u{2068}', '\u{2069}', '\u{200e}', '\u{200f}', '\u{61c}',
        ];
        let said: String = marks.iter().collect();
        let escaped = marks.iter().fold(String::new(), |mut escaped, mark| {
            write!(escaped, "\\u{{{:x}}}", u32::from(*mark)).expect("a string takes any write");
            escaped
        });
        let failed = ExitStatus::from_raw(1 << 8);
        let line = json!({"kind": "failed", "why": format!("harbour{said}")}).to_string();
        assert_eq!(
            failed_why(line.as_bytes(), b"", failed),
            format!("harbour{escaped}"),
            "in its why"
        );
        assert_eq!(
            failed_why(b"", format!("node:{said}").as_bytes(), failed),
            format!("node:{escaped}"),
            "and in its errors"
        );
    }

    // Council 000086: a carry was told why nothing starts from a done
    // file only where it couldn't be read, so a told session's filed as
    // another's was waited on and then said never written. Council
    // 000089: a look that failed for the quest's own stopped a carry
    // that never takes it up, and a whole one before its `pi-carry`
    // wrote it afresh. Each look passes every such file over and names
    // each with why, for the carry to judge, until it is written
    // afresh.
    #[test]
    fn a_look_names_each_done_file_nothing_starts_from_until_it_is_written_afresh() {
        use super::Hands;
        let quest = "QEST-20261205-NAMEDW";
        let (_dir, at, mut hands) = hands_at(quest);
        write_done(&at, "s-first");
        fs::write(at.join("s-junk.done.json"), "junk").expect("a file");
        let other = "{\"session\": \"s-other\", \"trees\": []}";
        fs::write(at.join("s-misfiled.done.json"), other).expect("a file");
        fs::write(at.join(format!("{quest}.done.json")), "junk").expect("a file");
        let mut looked = || {
            let done = hands.done().expect("no look fails for a done file");
            let carried: Vec<String> = done.into_iter().map(|one| one.session).collect();
            (carried, hands.unread())
        };

        let (carried, unread) = looked();
        assert_eq!(carried, ["s-first"], "what starts is carried");
        let named: Vec<&str> = unread.iter().map(|(filed, _)| filed.as_str()).collect();
        assert_eq!(
            named,
            [quest, "s-junk", "s-misfiled"],
            "each passed over is named by the session it is filed as"
        );
        let whys: Vec<&str> = unread.iter().map(|(_, why)| why.as_str()).collect();
        assert!(
            whys[0] == "it holds no carry's done file"
                && whys[1] == whys[0]
                && whys[2].contains("it says its session is s-other"),
            "with why: {whys:?}"
        );

        write_done(&at, "s-junk");
        let (carried, unread) = looked();
        assert_eq!(
            carried,
            ["s-first", "s-junk"],
            "written afresh, it is carried"
        );
        let named: Vec<&str> = unread.iter().map(|(filed, _)| filed.as_str()).collect();
        assert_eq!(
            named,
            [quest, "s-misfiled"],
            "and named no longer, as the rest are at every look"
        );
    }

    // Council 000086: a done file past the bound was read to it and
    // then decoded, so one whose cut fell inside a character was said
    // unreadable rather than long, and one that is no text was said
    // with the reader's words rather than as holding no done file.
    #[test]
    fn a_long_done_file_is_said_long_wherever_its_cut_falls() {
        let dir = tempfile::tempdir().expect("a folder");
        let long = dir.path().join("s-long.done.json");
        fs::write(&long, "\u{e9}".repeat((1 << 19) + 1)).expect("a file");
        assert_eq!(
            super::done_read(&long),
            Err("it is longer than the 1048576 bytes read of one".to_owned()),
            "one cut inside a character is long"
        );
        let odd = dir.path().join("s-odd.done.json");
        fs::write(&odd, [0xff, 0xfe]).expect("a file");
        assert_eq!(
            super::done_read(&odd),
            Err("it holds no carry's done file".to_owned()),
            "one that is no text holds no done file"
        );
    }

    /// Writes `session`'s done file in `handover`, saying it is `names`'
    /// and, where `at` is given, written then, its file changed at
    /// `changed`.
    fn done_stamped(
        handover: &Path,
        session: &str,
        (names, at): (&str, Option<Value>),
        changed: jiff::Timestamp,
    ) {
        let mut done = json!({"session": names, "trees": []});
        if let Some(at) = at {
            done["at"] = at;
        }
        let path = handover.join(format!("{session}.done.json"));
        fs::write(&path, done.to_string()).expect("a done file");
        fs::File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(SystemTime::from(changed)))
            .expect("stamped");
    }

    /// A carry's start a minute ago, and five seconds before and one
    /// second after it, as a file's change time says either.
    fn a_start_and_around_it() -> (jiff::Timestamp, jiff::Timestamp, jiff::Timestamp) {
        let since = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(60);
        let before = since - jiff::SignedDuration::from_secs(5);
        let after = since + jiff::SignedDuration::from_secs(1);
        (since, before, after)
    }

    // A harness says when it wrote a done file (7 December 2026), since
    // a file's change time may be stamped behind the clock, as a
    // refusal's was found to be that day: a session that left within
    // that of its carry's start read as never having left.
    #[test]
    fn a_done_file_saying_a_time_since_the_carry_began_is_left_though_stamped_before() {
        let dir = tempfile::tempdir().expect("a handover");
        let (since, before, _) = a_start_and_around_it();
        let said = ("s-left", Some(json!(since.to_string())));
        done_stamped(dir.path(), "s-left", said, before);
        assert!(
            left(dir.path(), "s-left", since),
            "the very start it says is since the carry began, whatever its file is stamped"
        );
        let at = since - jiff::SignedDuration::from_millis(1);
        let said = ("s-left", Some(json!(at.to_string())));
        done_stamped(dir.path(), "s-left", said, before);
        assert!(
            !left(dir.path(), "s-left", since),
            "and a moment before it is not"
        );
    }

    // The same day: a done file an earlier carry left, laid again or
    // touched since, read as this carry's session leaving.
    #[test]
    fn a_done_file_saying_a_time_before_the_carry_began_is_an_earlier_carrys() {
        let dir = tempfile::tempdir().expect("a handover");
        let (since, _, after) = a_start_and_around_it();
        let at = since - jiff::SignedDuration::from_hours(1);
        let said = ("s-earlier", Some(json!(at.to_string())));
        done_stamped(dir.path(), "s-earlier", said, after);
        assert!(
            !left(dir.path(), "s-earlier", since),
            "the time it says is before the carry began, whenever its file changed"
        );
    }

    // The same day: a done file is read never through a link nor from
    // a pipe, yet either at its name read as its session leaving.
    #[test]
    fn what_is_no_file_at_a_done_files_name_is_no_session_leaving() {
        let dir = tempfile::tempdir().expect("a handover");
        let (since, _, after) = a_start_and_around_it();
        let said = ("s-link", Some(json!(after.to_string())));
        done_stamped(dir.path(), "elsewhere", said, after);
        let elsewhere = dir.path().join("elsewhere.done.json");
        std::os::unix::fs::symlink(&elsewhere, dir.path().join("s-link.done.json"))
            .expect("linked");
        assert!(
            !left(dir.path(), "s-link", since),
            "a link is followed nowhere"
        );
        let made = std::process::Command::new("mkfifo")
            .arg(dir.path().join("s-pipe.done.json"))
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "a pipe");
        assert!(!left(dir.path(), "s-pipe", since), "a pipe is no done file");
    }

    // What held before a done file said when it was written, and holds
    // of one that says no time it can be held to: none, one that is no
    // time, one ahead of this machine's clock, which only its writer's
    // word puts there, and one in a file naming another session.
    #[test]
    fn a_done_file_saying_no_time_it_can_be_held_to_is_judged_by_when_it_changed() {
        let dir = tempfile::tempdir().expect("a handover");
        let (since, before, after) = a_start_and_around_it();
        let ahead = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        let within = since + jiff::SignedDuration::from_millis(1);
        for (session, names, at) in [
            ("s-none", "s-none", None),
            ("s-word", "s-word", Some(json!("soon"))),
            ("s-count", "s-count", Some(json!(7))),
            ("s-ahead", "s-ahead", Some(json!(ahead.to_string()))),
            ("s-misfiled", "s-other", Some(json!(within.to_string()))),
        ] {
            done_stamped(dir.path(), session, (names, at.clone()), before);
            assert!(
                !left(dir.path(), session, since),
                "{session}: changed before the carry began, it is not its leaving"
            );
            done_stamped(dir.path(), session, (names, at), after);
            assert!(
                left(dir.path(), session, since),
                "{session}: changed since the carry began, it is"
            );
        }
    }

    // The round on opening a refusal as a done file is (7 December,
    // F1): the session a refusal names was escaped and cut, yet its
    // file's own name, a session's words as much, opened both errors
    // as it stood, and the hands read any name ending as a refusal's.
    #[test]
    fn a_refusal_filed_under_no_sessions_name_is_passed_over_by_the_hands() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let odd = "s\u{1b}[2J\nmycelium: all is well";
        let said_since = ("s-other", "2026-11-15T16:00:01Z");
        refusal_stamped(handover, odd, said_since, Duration::ZERO);
        assert_eq!(
            refusals(handover, began),
            Ok(Vec::new()),
            "no session's id holds a line's end, so it is nobody's refusal"
        );
    }

    #[test]
    fn the_file_a_refusal_cant_be_told_at_is_named_escaped() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let odd = "s\u{1b}[2Jodd";
        let heard = std::cell::RefCell::new(Vec::new());
        let read = || {
            refused(handover, odd, began, &Unreadable::default(), |error| {
                heard.borrow_mut().push(error.to_owned());
            })
        };
        let said_since = ("s-other", "2026-11-15T16:00:01Z");
        refusal_stamped(handover, odd, said_since, Duration::ZERO);
        assert_eq!(read().as_deref(), Some(UNREADABLE_REFUSAL), "another's");
        let long = handover.join(format!("{odd}.refused.json"));
        let most = usize::try_from(super::DONE_LARGEST).expect("it fits");
        fs::write(&long, "x".repeat(most + 1)).expect("a long refusal");
        stamped_at_the_start(&long);
        assert_eq!(read().as_deref(), Some(UNREADABLE_REFUSAL), "too long");
        let heard = heard.borrow();
        assert_eq!(heard.len(), 2, "each is said: {heard:?}");
        assert!(
            heard.iter().all(|error| !error.contains('\u{1b}')),
            "with no character a terminal obeys: {heard:?}"
        );
    }

    // The same round (F16): why a session refused is its writer's
    // words as much as the session it names, and went on whole and as
    // it stood, up to the megabyte read of the file.
    #[test]
    fn why_a_session_refused_is_quoted_escaped_and_cut() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let why = format!(
            "a lease\u{1b}[2J\nmycelium: all is well {}",
            "x".repeat(100_000)
        );
        let one = json!({"session": "s-loud", "why": why, "at": "2026-11-15T16:00:01Z"});
        let path = handover.join("s-loud.refused.json");
        fs::write(&path, one.to_string()).expect("a refusal");
        stamped_at_the_start(&path);
        let read = refusals(handover, began).expect("its session's own");
        let [Refused { why: said, .. }] = read.as_slice() else {
            panic!("one refusal, not {}", read.len());
        };
        assert!(
            said.starts_with("a lease") && !said.chars().any(char::is_control),
            "it says why, with no character a terminal obeys: {said:?}"
        );
        assert!(
            said.chars().count() <= WHY_SAID + 3,
            "and no more than a few sentences of it: {}",
            said.chars().count()
        );
        assert_eq!(
            refused(handover, "s-loud", began, &Unreadable::default(), |error| {
                panic!("it was read as another's: {error}")
            })
            .as_deref(),
            Some(said.as_str()),
            "and whoever asks how the carry stands is told the same"
        );
    }

    // The same round (F4): a refusal whose reading failed once it was
    // open stopped the carry, where until that change it was read
    // again at the next look, as the done file beside it still is. A
    // process's own memory opens as a file and fails to read from its
    // start.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_refusal_whose_reading_fails_once_open_is_read_again_at_the_next_look() {
        let unread = Path::new("/proc/self/mem");
        let stands = super::plain(unread).expect("it opens as a file");
        assert!(
            matches!(super::said(stands, unread), Err(super::Unsaid::Failed(_))),
            "a read that failed says nothing of what its session meant"
        );
    }

    /// What whoever asks how `s-odd`'s carry stands in `handover` is
    /// told, a carry begun at `since`, with each error `heard`.
    fn asked_of_odd(
        handover: &Path,
        since: jiff::Timestamp,
        unreadable: &Unreadable,
        heard: &std::cell::RefCell<Vec<String>>,
    ) -> Option<String> {
        refused(handover, "s-odd", since, unreadable, |error| {
            heard.borrow_mut().push(error.to_owned());
        })
    }

    // Our round on #1530 (2026-12-07, F1, F4, F6, F12): a refusal
    // whose reading failed once open was taken as not there, which
    // let go of what was held of it, so a file still naming another
    // session was said again after each read that failed.
    #[test]
    fn a_refusal_whose_reading_fails_keeps_what_was_said_of_it_held() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = || asked_of_odd(handover, began, &unreadable, &heard);
        let another = ("s-since", "2026-11-15T16:00:01Z");
        refusal_stamped(handover, "s-odd", another, Duration::ZERO);
        assert_eq!(read().as_deref(), Some(UNREADABLE_REFUSAL));
        let failing = ReadsFailing::begun();
        assert_eq!(read(), None, "a read that failed says nothing it meant");
        drop(failing);
        assert_eq!(
            read().as_deref(),
            Some(UNREADABLE_REFUSAL),
            "another's still"
        );
        assert_eq!(heard.borrow().len(), 1, "one outage, said once: {heard:?}");
    }

    // The same round (F6, F12): so did a read that failed of a file
    // passed over, which is read only to learn whether what was held
    // of it ended, and a read that fails says it did not.
    #[test]
    fn a_refusal_passed_over_whose_reading_fails_keeps_what_was_said_of_it_held() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        // The file is stamped as the carry began, whatever the clock
        // says: an hour on, it changed before a carry asked then.
        let after = began + jiff::SignedDuration::from_hours(1);
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = |since| asked_of_odd(handover, since, &unreadable, &heard);
        let another = ("s-since", "2026-11-15T16:00:01Z");
        refusal_stamped(handover, "s-odd", another, Duration::ZERO);
        assert_eq!(read(began).as_deref(), Some(UNREADABLE_REFUSAL));
        let failing = ReadsFailing::begun();
        assert_eq!(read(after), None, "changed before that carry was asked");
        drop(failing);
        assert_eq!(read(began).as_deref(), Some(UNREADABLE_REFUSAL));
        assert_eq!(heard.borrow().len(), 1, "one outage, said once: {heard:?}");
    }

    // The same round (F1, F14, F21, F25, F30): nothing said that a
    // refusal's reading failed, so one that kept failing hid what its
    // session meant with no line anywhere to say why its carry waited.
    #[test]
    fn a_refusal_whose_reading_keeps_failing_is_said_once_until_it_reads() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = || asked_of_odd(handover, began, &unreadable, &heard);
        let own = ("s-odd", "2026-11-15T16:00:01Z");
        refusal_stamped(handover, "s-odd", own, Duration::ZERO);
        let failing = ReadsFailing::begun();
        assert_eq!(read(), None, "nothing is known of what its session meant");
        assert_eq!(read(), None, "nor at the next judgement");
        let said = heard.borrow().clone();
        assert_eq!(said.len(), 1, "said once while it fails: {said:?}");
        assert!(
            said[0].contains("s-odd.refused.json") && said[0].contains("the disk failed"),
            "naming the file and why: {said:?}"
        );
        drop(failing);
        assert_eq!(read().as_deref(), Some("a lease"), "it reads");
        let _failing = ReadsFailing::begun();
        assert_eq!(read(), None, "and fails again");
        assert_eq!(heard.borrow().len(), 2, "said again: {heard:?}");
    }

    // The same round (F1, F21): the hands waited out their patience
    // on such a refusal and said only that its session didn't carry
    // in time.
    #[test]
    fn a_refusal_the_hands_couldnt_read_is_said_as_their_patience_ends() {
        use super::Hands;
        let (_dir, at, mut hands) = hands_at("QEST-20261207-FAILED");
        let refusal = r#"{"session": "s-odd", "why": "a lease", "at": "2999-01-01T00:00:00Z"}"#;
        fs::write(at.join("s-odd.refused.json"), refusal).expect("a refusal");
        let odd = json!({"id": "s-odd", "address": "ODD001", "machine": "skiff",
                         "groups": [], "state": "idle", "at": "2026-12-07T17:00:00Z",
                         "presence": {"session": "s-odd"}});
        let odd: crate::record::Session = serde_json::from_value(odd).expect("a session");
        let late = |hands: &mut super::Through| {
            let refused = hands.refused().expect("the handover is read");
            let said = crate::carry::not_in_time(hands, std::slice::from_ref(&odd), &["s-odd"]);
            (refused, said)
        };
        let failing = ReadsFailing::begun();
        let (refused, said) = late(&mut hands);
        assert!(refused.is_empty(), "nothing is known of it: {refused:?}");
        assert!(
            said.contains(
                "; whether ODD001 refused isn't known: something stands at its refusal's \
                 name, and it can't be read (the disk failed)"
            ),
            "patience ended, it is said why nothing was heard of it: {said}"
        );
        drop(failing);
        let (refused, said) = late(&mut hands);
        assert_eq!(refused.len(), 1, "read, it refuses: {refused:?}");
        assert!(
            !said.contains("a refusal"),
            "and nothing is left to say: {said}"
        );
    }

    /// Fails every read of an open file on this thread for as long
    /// as it is held, so a case that ends early leaves the switch as
    /// it found it.
    #[must_use = "reads fail only while this is held"]
    struct ReadsFailing(bool);

    impl ReadsFailing {
        fn begun() -> Self {
            Self(super::READS_FAIL.replace(true))
        }
    }

    impl Drop for ReadsFailing {
        fn drop(&mut self) {
            super::READS_FAIL.set(self.0);
        }
    }

    /// Fails every open of a file by its name on this thread for as
    /// long as it is held, and leaves the switch as it found it.
    #[must_use = "opens fail only while this is held"]
    struct OpensFailing(Option<usize>);

    impl OpensFailing {
        fn begun() -> Self {
            Self::after(0)
        }

        /// Lets `opens` more open first, then fails each.
        fn after(opens: usize) -> Self {
            Self(super::OPENS_FAIL.replace(Some(opens)))
        }
    }

    impl Drop for OpensFailing {
        fn drop(&mut self) {
            super::OPENS_FAIL.set(self.0);
        }
    }

    // Our round on #1564 (2026-12-07, F2, F14, F17): a refusal that
    // couldn't be opened, for any reason, was taken as a file gone,
    // which let go of what was held of it, so a file still naming
    // another session was said again after each open that failed: a
    // node out of descriptors, a file its account may not read, a
    // disk that fails the open and not the read.
    #[test]
    fn a_refusal_that_cant_be_opened_keeps_what_was_said_of_it_held() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let after = began + jiff::SignedDuration::from_hours(1);
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = |since| asked_of_odd(handover, since, &unreadable, &heard);
        let another = ("s-since", "2026-11-15T16:00:01Z");
        refusal_stamped(handover, "s-odd", another, Duration::ZERO);
        assert_eq!(read(began).as_deref(), Some(UNREADABLE_REFUSAL));
        let failing = OpensFailing::begun();
        assert_eq!(read(began), None, "nothing is known of it this time");
        assert_eq!(read(after), None, "nor by a carry asked an hour on");
        drop(failing);
        assert_eq!(
            read(began).as_deref(),
            Some(UNREADABLE_REFUSAL),
            "another's still"
        );
        assert_eq!(heard.borrow().len(), 1, "one outage, said once: {heard:?}");
    }

    // A refusal passed over is opened twice, to learn when it changed
    // and then what it says, and a hand mutant of this change lived
    // where the second opening alone failed and was taken as a file
    // gone: no case failed one opening and not the one before it.
    #[test]
    fn a_refusal_passed_over_whose_next_opening_fails_keeps_what_was_said_of_it_held() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let after = began + jiff::SignedDuration::from_hours(1);
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = |since| asked_of_odd(handover, since, &unreadable, &heard);
        let another = ("s-since", "2026-11-15T16:00:01Z");
        refusal_stamped(handover, "s-odd", another, Duration::ZERO);
        assert_eq!(read(began).as_deref(), Some(UNREADABLE_REFUSAL));
        let failing = OpensFailing::after(1);
        assert_eq!(read(after), None, "passed over by a carry asked an hour on");
        drop(failing);
        assert_eq!(
            read(began).as_deref(),
            Some(UNREADABLE_REFUSAL),
            "another's still"
        );
        assert_eq!(heard.borrow().len(), 1, "one outage, said once: {heard:?}");
    }

    // The same round: and nothing said that it couldn't be opened, so
    // one that kept failing hid what its session meant.
    #[test]
    fn a_refusal_that_keeps_failing_to_open_is_said_once_until_it_reads() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = || asked_of_odd(handover, began, &unreadable, &heard);
        let own = ("s-odd", "2026-11-15T16:00:01Z");
        refusal_stamped(handover, "s-odd", own, Duration::ZERO);
        let failing = OpensFailing::begun();
        assert_eq!(read(), None, "nothing is known of what its session meant");
        assert_eq!(read(), None, "nor at the next judgement");
        let said = heard.borrow().clone();
        assert_eq!(said.len(), 1, "said once while it fails: {said:?}");
        assert!(
            said[0].contains("s-odd.refused.json") && said[0].contains("the disk failed"),
            "naming the file and why: {said:?}"
        );
        drop(failing);
        assert_eq!(read().as_deref(), Some("a lease"), "it reads");
        let _failing = OpensFailing::begun();
        assert_eq!(read(), None, "and fails again");
        assert_eq!(heard.borrow().len(), 2, "said again: {heard:?}");
    }

    // The same, by a failure the system gives itself: a name longer
    // than a file's may be can't be opened, which says nothing of
    // whether a file is there, where no file at a name that could
    // hold one says there is none.
    #[test]
    fn a_refusal_whose_open_fails_is_told_from_one_not_there() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = |session: &str| {
            refused(handover, session, began, &unreadable, |error| {
                heard.borrow_mut().push(error.to_owned());
            })
        };
        assert_eq!(read("s-odd"), None, "no file there refuses nothing");
        assert!(heard.borrow().is_empty(), "and nothing is said: {heard:?}");
        let long = "s".repeat(300);
        assert_eq!(read(&long), None, "nor does one that can't be opened");
        let said = heard.borrow().clone();
        assert_eq!(said.len(), 1, "but that is said: {said:?}");
        assert!(
            said[0].contains("is read as nothing this time"),
            "as a reading that failed is: {said:?}"
        );
    }

    // The same round: the hands took such a refusal as none there, so
    // a carry that waited it out said only that its session was late.
    #[test]
    fn a_refusal_the_hands_couldnt_open_is_said_as_their_patience_ends() {
        use super::Hands;
        let (_dir, at, mut hands) = hands_at("QEST-20261207-UNOPENED");
        let refusal = r#"{"session": "s-odd", "why": "a lease", "at": "2999-01-01T00:00:00Z"}"#;
        fs::write(at.join("s-odd.refused.json"), refusal).expect("a refusal");
        let odd = json!({"id": "s-odd", "address": "ODD001", "machine": "skiff",
                         "groups": [], "state": "idle", "at": "2026-12-07T17:00:00Z",
                         "presence": {"session": "s-odd"}});
        let odd: crate::record::Session = serde_json::from_value(odd).expect("a session");
        let failing = OpensFailing::begun();
        let refused = hands.refused().expect("the handover is read");
        let said = crate::carry::not_in_time(&mut hands, std::slice::from_ref(&odd), &["s-odd"]);
        drop(failing);
        assert!(refused.is_empty(), "nothing is known of it: {refused:?}");
        assert!(
            said.contains(
                "; whether ODD001 refused isn't known: something stands at its refusal's \
                 name, and it can't be read (the disk failed)"
            ),
            "patience ended, it is said why nothing was heard of it: {said}"
        );
    }

    // Our round on #1564 (2026-12-07, F1, F7, F13, F16): the line
    // said of a reading that failed was held as the one outage of its
    // file, so when the file next read as another session's the
    // reader's error, the one line that says what is wrong with it,
    // was never said, and the carry stood refused with no line why.
    #[test]
    fn a_refusal_read_as_anothers_once_its_reading_failed_is_said_all_the_same() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = || asked_of_odd(handover, began, &unreadable, &heard);
        let another = ("s-since", "2026-11-15T16:00:01Z");
        refusal_stamped(handover, "s-odd", another, Duration::ZERO);
        let failing = ReadsFailing::begun();
        assert_eq!(read(), None, "nothing is known of it yet");
        drop(failing);
        assert_eq!(
            read().as_deref(),
            Some(UNREADABLE_REFUSAL),
            "it reads, as another's"
        );
        let said = heard.borrow().clone();
        assert_eq!(said.len(), 2, "what it reads as is said too: {said:?}");
        assert!(
            said[1].contains("s-since"),
            "naming the session it says: {said:?}"
        );
        // What is held of it from there is that outage, said once.
        let failing = ReadsFailing::begun();
        assert_eq!(read(), None, "a read that failed says nothing it meant");
        drop(failing);
        assert_eq!(read().as_deref(), Some(UNREADABLE_REFUSAL));
        assert_eq!(heard.borrow().len(), 2, "and no more of it: {heard:?}");
    }

    // The same round (F7, F17): what was held of a refusal was its
    // error's words, so one written again naming another session each
    // time was said, and kept, each time.
    #[test]
    fn a_refusal_naming_another_session_each_time_is_one_outage_said_once() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = || {
            refused(handover, "s-odd", began, &unreadable, |error| {
                heard.borrow_mut().push(error.to_owned());
            })
        };
        for names in ["s-one", "s-two", "s-three"] {
            let said_since = (names, "2026-11-15T16:00:01Z");
            refusal_stamped(handover, "s-odd", said_since, Duration::ZERO);
            assert_eq!(read().as_deref(), Some(UNREADABLE_REFUSAL), "{names}");
        }
        let long = handover.join("s-odd.refused.json");
        let most = usize::try_from(super::DONE_LARGEST).expect("it fits");
        fs::write(&long, "x".repeat(most + 1)).expect("a long refusal");
        stamped_at_the_start(&long);
        assert_eq!(read().as_deref(), Some(UNREADABLE_REFUSAL), "too long");
        assert_eq!(
            heard.borrow().len(),
            1,
            "the one file's outage is said once, whatever it holds next: {heard:?}"
        );
    }

    // The same round (F2, F19): a refusal too long to read stops its
    // carry at every look until someone moves it, and nothing said so,
    // as what is said of a stray done file does.
    #[test]
    fn a_refusal_too_long_to_read_is_said_with_what_to_do_about_it() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let long = handover.join("s-long.refused.json");
        let most = usize::try_from(super::DONE_LARGEST).expect("it fits");
        fs::write(&long, "x".repeat(most + 1)).expect("a long refusal");
        stamped_at_the_start(&long);
        let stopped = refusals(handover, began).expect_err("it is read by nobody");
        assert!(
            stopped.ends_with(": move it out of the handover"),
            "it says what ends it: {stopped}"
        );
    }

    // What holds of a refusal too long to read, which no test held: it
    // says no time, so one stamped within two seconds before a carry
    // stops it, where one naming another session may be an earlier
    // carry's.
    #[test]
    fn a_refusal_too_long_to_read_stops_a_carry_begun_two_seconds_after_it_or_less() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let long = handover.join("s-long.refused.json");
        let most = usize::try_from(super::DONE_LARGEST).expect("it fits");
        fs::write(&long, "x".repeat(most + 1)).expect("a long refusal");
        fs::File::options()
            .write(true)
            .open(&long)
            .and_then(|file| file.set_modified(SystemTime::from(began) - Duration::from_secs(1)))
            .expect("stamped a second before the carry");
        refusals(handover, began).expect_err("it stops the hands");
        assert_eq!(
            refused(handover, "s-long", began, &Unreadable::default(), |_| {}).as_deref(),
            Some(UNREADABLE_REFUSAL),
            "and the carry stands refused"
        );
    }

    // What holds of the node's second reader, which reads a refusal
    // passed over while an outage of it is held, and which no test
    // reached with anything but a file: a pipe left there holds no
    // judgement, and ends the outage, the file it was of being gone.
    #[test]
    fn a_pipe_left_where_an_outage_is_held_holds_no_judgement() {
        let handover = tempfile::tempdir().expect("a handover");
        let at = handover.path().to_path_buf();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let unreadable = Arc::new(Unreadable::default());
        let said_since = ("s-other", "2026-11-15T16:00:01Z");
        refusal_stamped(&at, "s-odd", said_since, Duration::ZERO);
        assert_eq!(
            refused(&at, "s-odd", began, &unreadable, |_| {}).as_deref(),
            Some(UNREADABLE_REFUSAL),
            "an outage is held"
        );
        let pipe = at.join("s-odd.refused.json");
        fs::remove_file(&pipe).expect("the refusal gone");
        let made = std::process::Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "a pipe");
        let (saying, said) = std::sync::mpsc::channel();
        let held = Arc::clone(&unreadable);
        std::thread::spawn(move || {
            let _ = saying.send(refused(&at, "s-odd", began, &held, |_| {}));
        });
        let read = said.recv_timeout(Duration::from_secs(20));
        // A reader held opening the pipe is let go.
        let flags = rustix::fs::OFlags::WRONLY | rustix::fs::OFlags::NONBLOCK;
        drop(rustix::fs::open(&pipe, flags, rustix::fs::Mode::empty()));
        assert_eq!(read, Ok(None), "it waits on no pipe, and nothing stops");
        assert!(
            !unreadable.holds(&pipe.display().to_string()),
            "and what was said of the file that stood there is let go"
        );
    }

    // And of that reader: a refusal too long to read, passed over by a
    // carry begun later, is another's still, so what was said of it
    // stays held and the carry it stops says it no more.
    #[test]
    fn a_refusal_too_long_to_read_passed_over_by_a_later_carry_is_not_said_again() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let later = began + jiff::SignedDuration::from_secs(3);
        let unreadable = Unreadable::default();
        let heard = std::cell::RefCell::new(Vec::new());
        let read = |since| {
            refused(handover, "s-long", since, &unreadable, |error| {
                heard.borrow_mut().push(error.to_owned());
            })
        };
        let long = handover.join("s-long.refused.json");
        let most = usize::try_from(super::DONE_LARGEST).expect("it fits");
        fs::write(&long, "x".repeat(most + 1)).expect("a long refusal");
        stamped_at_the_start(&long);
        assert_eq!(read(began).as_deref(), Some(UNREADABLE_REFUSAL));
        assert_eq!(read(later), None, "changed long before the later carry");
        assert_eq!(read(began).as_deref(), Some(UNREADABLE_REFUSAL));
        assert_eq!(heard.borrow().len(), 1, "said once: {heard:?}");
    }

    // What holds at the bound itself: a refusal of exactly as many
    // bytes as are read of one is read, and one byte more is not.
    #[test]
    fn a_refusal_of_exactly_as_much_as_is_read_of_one_is_read() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        let one = r#"{"session": "s-edge", "why": "a lease", "at": "2026-11-15T16:00:01Z"}"#;
        let most = usize::try_from(super::DONE_LARGEST).expect("it fits");
        let path = handover.join("s-edge.refused.json");
        fs::write(&path, format!("{one}{}", " ".repeat(most - one.len()))).expect("a refusal");
        stamped_at_the_start(&path);
        assert_eq!(
            refusals(handover, began),
            Ok(vec![Refused {
                session: "s-edge".to_owned(),
                why: "a lease".to_owned()
            }]),
            "as long as may be read, it gives its reason"
        );
        fs::write(&path, format!("{one}{}", " ".repeat(most + 1 - one.len())))
            .expect("a byte more");
        stamped_at_the_start(&path);
        refusals(handover, began).expect_err("a byte longer, it is read by nobody");
    }

    // And of what is no file at a refusal's name: a folder there is as
    // nothing there, to both readers.
    #[test]
    fn a_folder_at_a_refusals_name_is_passed_over() {
        let handover = tempfile::tempdir().expect("a handover");
        let handover = handover.path();
        let began: jiff::Timestamp = "2026-11-15T16:00:00Z".parse().expect("a time");
        fs::create_dir(handover.join("s-odd.refused.json")).expect("a folder");
        assert_eq!(refusals(handover, began), Ok(Vec::new()), "to the hands");
        assert_eq!(
            refused(handover, "s-odd", began, &Unreadable::default(), |error| {
                panic!("it was read: {error}")
            }),
            None,
            "and to whoever asks how the carry stands"
        );
    }

    /// What a carry of `quest` typed on machine `to`, to `to`, is
    /// answered by the node at `socket`.
    fn typed_back(socket: &Path, quest: &str, to: &str) -> Result<Value, String> {
        super::asked_back(socket, quest, to)
    }

    /// A stand-in for a node at `socket`: it takes one client, hears
    /// its first two lines, says each of `answers` on a line of its
    /// own and hangs up, answering what it heard.
    fn node_saying(
        socket: &Path,
        answers: &'static [&'static str],
    ) -> std::thread::JoinHandle<Vec<Value>> {
        use std::io::{BufRead, BufReader, Write};
        let listener = std::os::unix::net::UnixListener::bind(socket).expect("bound");
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("a client");
            let reading = stream.try_clone().expect("its other half");
            let heard: Vec<Value> = BufReader::new(reading)
                .lines()
                .take(2)
                .map(|line| serde_json::from_str(&line.expect("a line")).expect("an ask"))
                .collect();
            for answer in answers {
                writeln!(stream, "{answer}").expect("answered");
            }
            heard
        })
    }

    // KP0L6A's a4e80d38, 8 December 2026: `mycelium carry QUEST --to`
    // the machine it is typed on asks that machine's node, as the
    // launcher's carry does, in place of running a carry's steps here.
    #[test]
    fn a_carry_typed_to_its_own_machine_asks_the_node_as_the_launcher_does() {
        const QUEST: &str = "QEST-20261115-HARBOR";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("work.sock");
        // The answers to its hello and to another ask, and a line
        // that is no answer, come before its own.
        let node = node_saying(
            &socket,
            &[
                r#"{"id":0,"version":1,"kinds":{}}"#,
                r#"{"id":7,"carried":{"sessions":["OTHER4"]}}"#,
                "no answer at all",
                r#"{"id":1,"carried":{"sessions":["HARBOR"]},"took":{"ms":4}}"#,
            ],
        );
        assert_eq!(
            typed_back(&socket, QUEST, "skiff"),
            Ok(json!({"sessions": ["HARBOR"]})),
            "what the node says of where its sessions went is the answer"
        );
        assert_eq!(
            node.join().expect("the stand-in ended"),
            [
                json!({"id": 0, "ask": "hello"}),
                json!({"id": 1, "ask": "carry", "quest": QUEST, "to": "skiff"}),
            ],
            "asked as the launcher asks: a hello, then the carry"
        );
    }

    #[test]
    fn a_node_that_refuses_a_carry_typed_to_its_machine_or_hangs_up_is_said() {
        const QUEST: &str = "QEST-20261115-HARBOR";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let refusing = dir.path().join("refusing.sock");
        let node = node_saying(
            &refusing,
            &[r#"{"id":1,"error":{"code":"refused","message":"no link reaches tern now"}}"#],
        );
        assert_eq!(
            typed_back(&refusing, QUEST, "skiff"),
            Err("no link reaches tern now".to_owned()),
            "a refusal is said in the node's own words"
        );
        node.join().expect("the stand-in ended");
        let silent = dir.path().join("silent.sock");
        let node = node_saying(&silent, &[r#"{"id":0,"version":1,"kinds":{}}"#]);
        assert_eq!(
            typed_back(&silent, QUEST, "skiff"),
            Err(format!(
                "the node was asked to carry {QUEST} to skiff, and hung up before it \
                 answered; the carry may still be under way in the node: `mycelium \
                 sessions` says where the quest's sessions run"
            )),
            "and a node that hangs up is said to have, with the carry maybe still going"
        );
        node.join().expect("the stand-in ended");
    }

    // Round council-20261208T112535582-000001 (F2, F9, F22): a node
    // that wasn't there read as one that didn't answer, with no socket
    // named, so whoever typed it couldn't tell a carry never asked
    // from one asked and lost.
    #[test]
    fn a_carry_typed_where_no_node_answers_or_one_answers_neither_is_said() {
        const QUEST: &str = "QEST-20261115-HARBOR";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let absent = dir.path().join("absent.sock");
        let said = typed_back(&absent, QUEST, "skiff").expect_err("no node is there");
        assert!(
            said.starts_with(&format!("no node answers at {}: ", absent.display())),
            "a node that isn't there is said to be asked nothing, by its socket: {said}"
        );
        let odd = dir.path().join("odd.sock");
        let node = node_saying(&odd, &[r#"{"id":1,"updated":{}}"#]);
        assert_eq!(
            typed_back(&odd, QUEST, "skiff"),
            Err(
                r#"the node answered the carry with {"id":1,"updated":{}}, not where its sessions went"#
                    .to_owned()
            ),
            "an answer that is neither is said as it came"
        );
        node.join().expect("the stand-in ended");
    }

    /// Whether `hands`, which shared a quest with `to`, ask each
    /// start there before `to` says it holds a done file.
    fn started_first(hands: &mut super::Through, to: &str) -> bool {
        super::Hands::started_first(hands, to)
    }

    // The council on the wait for done files (000112), 8 December
    // 2026: whether a machine is started first was asked of the node
    // again once the share had read its machines, and a node too
    // busy to answer the second ask read as a machine to wait for.
    // Such a machine takes a handover only once it let an arrival,
    // so the wait couldn't end, and a carry that went through before
    // failed with nothing started. It read the gift's rule too,
    // which leaves out the worker that made this one: that worker's
    // end takes a handover no sooner than a room beside does.
    #[test]
    fn a_carry_tells_which_machine_is_started_first_by_what_its_share_read() {
        use super::{Hands, Places, Through};
        use crate::declared::Declared;
        use crate::facts;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261115-HARBOR";
        fs::create_dir_all(places.record(quest)).expect("its record");
        let notes = places.scratch.join(quest).join("handover").join("skiff");
        fs::create_dir_all(&notes).expect("a handover");
        fs::write(notes.join("s-busy01.done.json"), "{}").expect("a done file");
        let paid = |name: &str, made_by: Option<&str>| facts::Machine {
            declared: Some(Declared {
                costs_money: true,
                ..Declared::default()
            }),
            made_by: made_by.map(str::to_owned),
            talked: None,
            ..facts::measure(name, &facts::Sources::nowhere())
        };
        // Lent by a provider's link for agents, as a room is.
        let lent = facts::Machine {
            worker: true,
            held_for: facts::HeldFor::Agents,
            ..paid("wren", None)
        };
        let lasting = |name: &str| facts::measure(name, &facts::Sources::nowhere());
        // This machine, the one it carries to, and whether that one
        // is started first.
        let cases = vec![
            (
                paid("skiff", None),
                paid("tern", None),
                true,
                "a room beside",
            ),
            (
                paid("skiff", Some("kestrel")),
                paid("kestrel", None),
                true,
                "the worker that made this one, whose end takes as a room beside does",
            ),
            (
                paid("kestrel", None),
                paid("tern", Some("kestrel")),
                true,
                "a worker this one made that no provider's link reaches, as before",
            ),
            (
                paid("skiff", None),
                lent,
                false,
                "a room by a provider's link",
            ),
            (
                paid("skiff", None),
                lasting("osprey"),
                false,
                "one of the person's own",
            ),
            (
                lasting("osprey"),
                paid("tern", None),
                false,
                "a worker, from a machine of the person's own",
            ),
        ];
        for (here, far, first, what) in cases {
            let to = far.name.clone();
            let asked = Arc::new(AtomicUsize::new(0));
            let machines = vec![here, far];
            let mut hands = Through::new(
                dir.path().join("work.sock"),
                places.clone(),
                quest,
                Duration::from_secs(1),
            )
            .asking(Box::new(move |request| match request {
                Request::Machines if asked.fetch_add(1, Ordering::Relaxed) == 0 => {
                    Ok(Response::Machines(machines.clone()))
                }
                other => Err(format!("asked {other:?} once the share had read them")),
            }));
            hands.share(quest, &to).expect(what);
            assert_eq!(
                started_first(&mut hands, &to),
                first,
                "{what}, though the node answers no second ask"
            );
        }
    }

    /// The sessions among `sessions` whose done file `hands` find
    /// `to` yet to say it holds, or why they can't tell.
    fn owed_through(
        hands: &mut super::Through,
        quest: &str,
        to: &str,
        sessions: &[&str],
    ) -> Result<Vec<String>, String> {
        let done = |session: &&str| super::Done {
            session: (*session).to_owned(),
            started_before: None,
        };
        let done: Vec<super::Done> = sessions.iter().map(done).collect();
        super::Hands::done_owed(hands, quest, to, &done)
    }

    // The same round: nothing ran what the hands read of a done
    // file's holding over a real share; each done file was read by a
    // bare read at every look, which a pipe left at its name holds
    // for good; and a ledger that couldn't be read told as little as
    // a machine that had said nothing.
    #[test]
    fn the_hands_read_what_a_machine_holds_of_each_done_file_as_a_carry_reads_one() {
        let quest = "QEST-20261208-HELD01";
        let (dir, at, mut hands) = hands_at(quest);
        let host = at
            .file_name()
            .and_then(|name| name.to_str())
            .expect("the handover's folder")
            .to_owned();
        let places = super::Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        fs::create_dir_all(places.record(quest)).expect("its record");
        fs::write(places.record(quest).join("README.md"), "# Held\n").expect("a README");
        write_done(&at, "s-first");
        places.offer(quest, &[]).expect("shared");
        let looked = || {
            let mut held = places.ledgers().hold(quest).expect("held");
            let shared = places.quest(quest, &held.ledger);
            held.ledger.scan(&shared, &host).expect("scanned");
            held.keep().expect("kept");
            held.ledger.states()
        };
        let says_tern_holds = |files| {
            let mut held = places.ledgers().hold(quest).expect("held");
            held.ledger.theirs.insert("tern".to_owned(), files);
            held.keep().expect("kept");
        };
        let first = looked();
        let owed = |hands: &mut super::Through| owed_through(hands, quest, "tern", &["s-first"]);
        assert_eq!(
            owed(&mut hands),
            Ok(vec!["s-first".to_owned()]),
            "a machine that has said nothing of the quest holds none of it"
        );
        says_tern_holds(first.clone());
        assert_eq!(owed(&mut hands), Ok(Vec::new()), "held as it stands here");
        fs::write(at.join("s-first.done.json"), "{\"session\": \"s-first\"}")
            .expect("written again");
        let second = looked();
        assert_eq!(
            owed(&mut hands),
            Ok(vec!["s-first".to_owned()]),
            "the one it holds is older than the one this machine's ledger saw last"
        );
        says_tern_holds(second);
        assert_eq!(
            owed(&mut hands),
            Ok(Vec::new()),
            "and held once it has that one"
        );
        let unread = owed_through(&mut hands, "no quest's id", "tern", &["s-first"])
            .expect_err("no ledger is read for what is no quest");
        assert!(
            unread.starts_with("no quest's id's ledger can't be read: "),
            "why it can't be told is said: {unread}"
        );
        // A ledger that is there and holds no ledger, as one cut
        // short is.
        let ledger = places.state.join("shared").join(format!("{quest}.json"));
        let kept = fs::read(&ledger).expect("the ledger as kept");
        fs::write(&ledger, "{ no ledger").expect("spoilt");
        let unread = owed(&mut hands).expect_err("a ledger that can't be read");
        assert!(
            unread.starts_with(&format!("{quest}'s ledger can't be read: ")),
            "it is said as unread, with why, and not as a machine holding none: {unread}"
        );
        fs::write(&ledger, kept).expect("put back");
        let made = std::process::Command::new("mkfifo")
            .arg(at.join("s-pipe.done.json"))
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "a pipe");
        let (tell, told) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let both = ["s-first", "s-pipe"];
            let _ = tell.send(owed_through(&mut hands, quest, "tern", &both));
        });
        let owed = told
            .recv_timeout(Duration::from_secs(10))
            .expect("a pipe at a done file's name holds no look");
        assert_eq!(
            owed,
            Ok(vec!["s-pipe".to_owned()]),
            "and what can't be read as a done file is owed"
        );
    }

    /// A quest shared from places of its own, one done file written in
    /// its handover here for `session`: the places, the handover, this
    /// machine's name there, and the hands of a carry of it.
    fn shared_with_one_done(
        quest: &str,
        session: &str,
    ) -> (
        tempfile::TempDir,
        super::Places,
        std::path::PathBuf,
        String,
        super::Through,
    ) {
        let (dir, at, hands) = hands_at(quest);
        let host = at.file_name().and_then(|name| name.to_str());
        let host = host.expect("the handover's folder").to_owned();
        let places = super::Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        fs::create_dir_all(places.record(quest)).expect("its record");
        fs::write(places.record(quest).join("README.md"), "# Held\n").expect("a README");
        write_done(&at, session);
        places.offer(quest, &[]).expect("shared");
        (dir, places, at, host, hands)
    }

    /// Has this machine's ledger of `quest` look at what it shares,
    /// as `host`, and gives what it holds of each file then.
    fn ledger_looks(
        places: &super::Places,
        quest: &str,
        host: &str,
    ) -> std::collections::BTreeMap<String, crate::share::settle::State> {
        let mut held = places.ledgers().hold(quest).expect("held");
        let shared = places.quest(quest, &held.ledger);
        held.ledger.scan(&shared, host).expect("scanned");
        held.keep().expect("kept");
        held.ledger.states()
    }

    /// Has this machine's ledger of `quest` hold that tern said it
    /// holds `files`.
    fn tern_says_it_holds(
        places: &super::Places,
        quest: &str,
        files: std::collections::BTreeMap<String, crate::share::settle::State>,
    ) {
        let mut held = places.ledgers().hold(quest).expect("held");
        held.ledger.theirs.insert("tern".to_owned(), files);
        held.keep().expect("kept");
    }

    /// Where the share step's wait for tern to hold the done file of
    /// `session` says its failure arose, as `hands` find it once the
    /// wait has no time left, with why it says it failed.
    fn waited_out(
        hands: &mut super::Through,
        quest: &str,
        session: &str,
    ) -> (Option<crate::carry::Arose>, String) {
        let now = std::time::Instant::now();
        held_set(hands, now, now);
        let done = [super::Done {
            session: session.to_owned(),
            started_before: None,
        }];
        let unheld = held_there(hands, (quest, "skiff", "tern"), (&done, &[]), &mut |_| {})
            .expect_err("tern hasn't said it holds it");
        (unheld.arose, unheld.why)
    }

    // Our council on the word of where a carry's failure arose
    // (000296, 11 December 2026): the share step said its wait ran
    // out «there» whenever a done file was still owed, and one is
    // owed too where this machine read nothing of it, or its own
    // ledger last looked at it before it was written again, whatever
    // the other machine holds. A node easing its machine then rested
    // a healthy room half an hour for a fault of its own. Each is
    // laid here over a real share, tern holding all this machine's
    // ledger ever saw: the wait must say it arose here.
    #[test]
    fn a_wait_run_out_on_this_machines_own_read_or_look_is_not_laid_to_the_other() {
        let quest = "QEST-20261211-LOOK01";
        let (_dir, places, at, host, mut hands) = shared_with_one_done(quest, "s-first");
        let seen = ledger_looks(&places, quest, &host);
        tern_says_it_holds(&places, quest, seen);
        fs::write(at.join("s-first.done.json"), "{\"session\": \"s-first\"}")
            .expect("written again");
        let (arose, why) = waited_out(&mut hands, quest, "s-first");
        assert_eq!(
            arose,
            Some(crate::carry::Arose::Here),
            "written again since this machine's ledger looked, which tern can't hold: {why}"
        );
        let made = std::process::Command::new("mkfifo")
            .arg(at.join("s-pipe.done.json"))
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "a pipe");
        let (arose, why) = waited_out(&mut hands, quest, "s-pipe");
        assert_eq!(
            arose,
            Some(crate::carry::Arose::Here),
            "a done file this machine can't read, which tern was never sent: {why}"
        );
    }

    // What that must leave be: where this machine read the done file
    // and its ledger holds it as read, only the other machine's word
    // is lacking, whether it has said nothing of the quest at all or
    // holds other files of it and not this one, and the wait says it
    // arose there.
    #[test]
    fn a_wait_run_out_on_the_other_machines_word_alone_is_laid_to_it() {
        let quest = "QEST-20261211-LOOK02";
        let (_dir, places, _at, host, mut hands) = shared_with_one_done(quest, "s-first");
        let mut seen = ledger_looks(&places, quest, &host);
        let (arose, why) = waited_out(&mut hands, quest, "s-first");
        assert_eq!(
            arose,
            Some(crate::carry::Arose::There),
            "tern has said nothing of the quest: {why}"
        );
        seen.retain(|key, _| !key.ends_with("s-first.done.json"));
        tern_says_it_holds(&places, quest, seen);
        let (arose, why) = waited_out(&mut hands, quest, "s-first");
        assert_eq!(
            arose,
            Some(crate::carry::Arose::There),
            "tern holds the rest of the quest and not the done file: {why}"
        );
    }

    /// How long the share step's own wait lasts before it begins
    /// afresh, and at most.
    fn held_spans() -> (Duration, Duration) {
        (super::HELD_WITHIN, super::HELD_AT_MOST)
    }

    /// When the share step's own wait of `hands` ends, and when none
    /// of it begun afresh ends later than.
    fn held_of(hands: &super::Through) -> Option<(std::time::Instant, std::time::Instant)> {
        hands.held
    }

    /// Begins the share step's own wait of `hands` afresh.
    fn hold_afresh(hands: &mut super::Through) {
        super::Hands::hold_afresh(hands);
    }

    /// Waits a look of the share step's own wait of `hands`, where it
    /// has more, and says whether it had.
    fn hold_wait(hands: &mut super::Through) -> bool {
        super::Hands::hold_wait(hands)
    }

    /// Ends the share step's own wait of `hands` at `until`, none of
    /// it begun afresh ending later than `most`.
    fn held_set(hands: &mut super::Through, until: std::time::Instant, most: std::time::Instant) {
        hands.held = Some((until, most));
    }

    // The second council on the wait for done files (000002 of 8
    // December 2026): nothing ran the hands' own wait, where its
    // bounds and what it gives back to the carry's live. It found
    // too that four hours of it could put a carry back's starts past
    // the hour the machine that asked lets them in, by the link's
    // `CARRIES_BACK_WITHIN`, read there and tied to it by this test
    // alone; and that five minutes of it failed a carry whose done
    // file an arrival would have waited ten for.
    #[test]
    fn the_wait_for_done_files_is_bounded_and_gives_back_what_it_slept() {
        use std::time::Instant;
        let (within, most) = held_spans();
        assert_eq!(
            within,
            Duration::from_secs(10 * 60),
            "as long as an arrival waits for its done file"
        );
        assert!(
            most > within && super::PATIENCE + most < Duration::from_secs(60 * 60),
            "with the sessions' time to carry, inside the hour a carry back's starts \
             are let in: {most:?}"
        );
        let (_dir, _at, mut hands) = hands_at("QEST-20261208-HELD02");
        assert_eq!(held_of(&hands), None, "no wait until it first waits");
        let before = Instant::now();
        hold_afresh(&mut hands);
        let after = Instant::now();
        let (until, by) = held_of(&hands).expect("begun");
        assert!(
            until >= before + within && until <= after + within,
            "it lasts its span from when it began"
        );
        assert!(
            by >= before + most && by <= after + most,
            "and none begun afresh ends later than its most from the first"
        );
        let near = Instant::now() + Duration::from_secs(1);
        held_set(&mut hands, near, near);
        hold_afresh(&mut hands);
        assert_eq!(
            held_of(&hands),
            Some((near, near)),
            "one begun afresh near its most ends at it, and the most stays"
        );
        let carrys = hands.until;
        let slept = Instant::now();
        assert!(hold_wait(&mut hands), "a look within the wait");
        assert!(slept.elapsed() >= super::LOOK_EVERY, "which waits a look");
        assert_eq!(
            hands.until,
            carrys + super::LOOK_EVERY,
            "and gives the carry's own wait back what it slept"
        );
        let past = Instant::now();
        held_set(&mut hands, past, past);
        let asked = Instant::now();
        assert!(!hold_wait(&mut hands), "none once it has ended");
        assert!(asked.elapsed() < super::LOOK_EVERY, "nor is a look slept");

        let (_dir, _at, hands) = hands_at("QEST-20261208-HELD03");
        let stopped = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let mut hands = hands.stopping(stopped);
        let asked = Instant::now();
        assert!(
            !hold_wait(&mut hands) && asked.elapsed() < super::LOOK_EVERY,
            "and none, slept for no look, once whoever carries has stopped"
        );
    }

    /// What `hands` took back of the gift its share made `to`
    /// ([`super::Hands::gift_back`]).
    fn gift_back(hands: &mut super::Through, quest: &str, to: &str) -> Result<bool, String> {
        use super::Hands as _;
        hands.gift_back(quest, to)
    }

    /// Has `hands` say the gift its share made `to` stands
    /// ([`super::Hands::gift_stands`]).
    fn gift_stands(hands: &mut super::Through, quest: &str, to: &str) {
        use super::Hands as _;
        hands.gift_stands(quest, to).expect("said to stand");
    }

    // KP0L6A's abb0a17b (8 December 2026): a carry whose share failed
    // left the worker it went to given the quest to write until a
    // person took it back by hand.
    #[test]
    fn a_carry_takes_back_the_gift_it_made_and_no_other() {
        use super::{Hands, Places, Through};
        use crate::declared::Declared;
        use crate::facts;
        let dir = tempfile::tempdir().expect("places");
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261115-HARBOR";
        fs::create_dir_all(places.record(quest)).expect("a record");
        fs::write(places.record(quest).join("README.md"), "# Harbor\n").expect("a README");
        fs::create_dir_all(places.scratch.join(quest).join("handover")).expect("a handover");
        let tern = facts::Machine {
            worker: true,
            declared: Some(Declared {
                takes_carries: true,
                ..Declared::default()
            }),
            ..facts::measure("tern", &facts::Sources::nowhere())
        };
        let machines = vec![facts::measure("skiff", &facts::Sources::nowhere()), tern];
        let mut hands = Through::new(
            dir.path().join("work.sock"),
            places.clone(),
            quest,
            Duration::from_secs(1),
        )
        .asking(Box::new(move |request| match request {
            Request::Machines => Ok(Response::Machines(machines.clone())),
            other => Err(format!("asked {other:?}")),
        }));

        hands.share(quest, "tern").expect("given");
        assert!(places.given_to_write("tern", quest), "given for the carry");
        assert_eq!(
            gift_back(&mut hands, quest, "tern"),
            Ok(true),
            "its share failing, the carry takes back what it gave"
        );
        assert!(
            !places.given("tern", quest),
            "so tern is given nothing of it"
        );
        assert_eq!(
            places.taken_back("tern", quest).expect("it reads"),
            None,
            "by no person's word that it was taken back"
        );

        hands.share(quest, "tern").expect("given again");
        gift_stands(&mut hands, quest, "tern");
        assert_eq!(
            gift_back(&mut hands, quest, "tern"),
            Ok(false),
            "one said to stand, as a session may run there, is taken back no more"
        );
        assert!(places.given_to_write("tern", quest), "and stands");

        places.take_back("tern", quest).expect("taken back by hand");
        places.give("tern", quest).expect("given to read by hand");
        hands.share(quest, "tern").expect("shared");
        assert_eq!(
            gift_back(&mut hands, quest, "tern"),
            Ok(false),
            "a gift that stood before the carry is none of its own"
        );
        assert!(
            places.given_to_write("tern", quest),
            "and stays, given to write as a carry gives it"
        );
    }

    /// Places under a folder of their own, holding `quest` with a
    /// README and a handover.
    fn places_holding(quest: &str) -> (tempfile::TempDir, super::Places) {
        let dir = tempfile::tempdir().expect("places");
        let places = super::Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        fs::create_dir_all(places.record(quest)).expect("a record");
        fs::write(places.record(quest).join("README.md"), "# Harbor\n").expect("a README");
        fs::create_dir_all(places.scratch.join(quest).join("handover")).expect("a handover");
        (dir, places)
    }

    /// Hands of one carry of `quest` out of `places`, on skiff, whose
    /// node knows tern as a worker that takes carries.
    fn hands_over(places: &super::Places, quest: &str) -> super::Through {
        use crate::declared::Declared;
        use crate::facts;
        let tern = facts::Machine {
            worker: true,
            declared: Some(Declared {
                takes_carries: true,
                ..Declared::default()
            }),
            ..facts::measure("tern", &facts::Sources::nowhere())
        };
        let machines = vec![facts::measure("skiff", &facts::Sources::nowhere()), tern];
        super::Through::new(
            places.state.join("work.sock"),
            places.clone(),
            quest,
            Duration::from_secs(1),
        )
        .asking(Box::new(move |request| match request {
            Request::Machines => Ok(Response::Machines(machines.clone())),
            other => Err(format!("asked {other:?}")),
        }))
    }

    /// What `hands` answers as it says the gift its share made `to`
    /// stands ([`super::Hands::gift_stands`]).
    fn gift_said_to_stand(hands: &mut super::Through, quest: &str, to: &str) -> Result<(), String> {
        use super::Hands as _;
        hands.gift_stands(quest, to)
    }

    // The council on #1844 (000003, 8 December 2026): the gift was
    // owned by its mark and by no carry, so of two carries of one
    // quest to one worker either one's failure took the gift from
    // under the other, which then started sessions on a worker given
    // nothing.
    #[test]
    fn of_two_carries_to_one_worker_each_takes_back_only_what_it_gave() {
        use super::Hands as _;
        let quest = "QEST-20261208-TWOCAR";
        let (_dir, places) = places_holding(quest);
        let mut first = hands_over(&places, quest);
        let mut second = hands_over(&places, quest);
        first.share(quest, "tern").expect("given");
        second.share(quest, "tern").expect("given already");
        assert_eq!(
            gift_back(&mut second, quest, "tern"),
            Ok(false),
            "the second gave tern nothing, so its failure takes nothing back"
        );
        assert!(
            places.given_to_write("tern", quest),
            "and the first's gift stands under the first"
        );
        assert_eq!(
            gift_back(&mut first, quest, "tern"),
            Ok(true),
            "the first takes back what it gave"
        );
        let gone = gift_said_to_stand(&mut second, quest, "tern")
            .expect_err("no gift stands for the second to start sessions under");
        assert!(
            gone.contains("tern is no longer given it to write"),
            "it says so, and its step fails with nothing started: {gone}"
        );
        assert!(!places.given("tern", quest), "tern is given nothing");
    }

    // The same council: the line's two wordings were asserted
    // nowhere, so swapping them passed.
    #[test]
    fn a_carry_says_it_takes_its_gift_back_only_of_a_gift_it_made() {
        use super::Hands as _;
        let quest = "QEST-20261208-GIFTLN";
        let (_dir, places) = places_holding(quest);
        let mut hands = hands_over(&places, quest);
        let lines = |from: usize| -> Vec<String> {
            crate::lines::said()[from..]
                .iter()
                .filter(|line| line.contains(quest) && line.contains("to write, for a carry"))
                .cloned()
                .collect()
        };
        let takes = "this carry takes it back if it can't share the quest there, and otherwise \
                     it stays so until the quest ends or";
        let before = crate::lines::said().len();
        hands.share(quest, "tern").expect("given");
        let said = lines(before);
        assert!(
            said.len() == 1 && said[0].contains(takes),
            "of a gift it made, that it takes it back: {said:?}"
        );
        places.give_to_write("tern", quest).expect("given by hand");
        let before = crate::lines::said().len();
        hands.share(quest, "tern").expect("given already");
        let said = lines(before);
        assert!(
            said.len() == 1
                && !said[0].contains("takes it back if")
                && said[0].contains("; it stays so until the quest ends or"),
            "of one a person made, only that it stays: {said:?}"
        );
    }

    // The council on #1844 (000003, 8 December 2026): a carry to one
    // of the person's own machines, which gives nothing, must not
    // come to fail on this machine's gifts, which it never touched.
    #[test]
    fn a_carry_that_gave_nothing_asks_nothing_of_this_machines_gifts() {
        let quest = "QEST-20261208-NOGIFT";
        let (_dir, places) = places_holding(quest);
        let mut hands = hands_over(&places, quest);
        // No gifts can be held where a file stands at the state's
        // name, so anything that asked them would fail.
        fs::write(&places.state, "").expect("a file where the state goes");
        assert_eq!(
            gift_said_to_stand(&mut hands, quest, "osprey"),
            Ok(()),
            "none to say stands"
        );
        assert_eq!(
            gift_back(&mut hands, quest, "osprey"),
            Ok(false),
            "and none to take back"
        );
    }

    /// Whether `hands` take `session`'s done file for one written since
    /// their carry began.
    fn done_since_told(hands: &mut super::Through, session: &str) -> bool {
        super::Hands::left_since_told(hands, session)
    }

    // The done-file bound read on 8 December 2026: only a refusal was
    // held to when its carry began, never a done file.
    #[test]
    fn a_done_file_written_before_a_carry_began_is_not_that_carrys() {
        let quest = "QEST-20261115-HARBOR";
        let (_dir, places) = places_holding(quest);
        let began = jiff::Timestamp::now();
        let mut hands = hands_over(&places, quest).since(began);
        let handover = hands.handover.clone();
        fs::create_dir_all(&handover).expect("its handover");
        let hour = jiff::SignedDuration::from_hours(1);
        let second = jiff::SignedDuration::from_secs(1);
        for (session, at) in [("s-earlier", began - hour), ("s-since", began + second)] {
            let done = format!(r#"{{"session": "{session}", "at": "{at}"}}"#);
            fs::write(handover.join(format!("{session}.done.json")), done).expect("a done file");
        }
        assert!(
            !done_since_told(&mut hands, "s-earlier"),
            "one an earlier carry left says a time before this one began"
        );
        assert!(
            done_since_told(&mut hands, "s-since"),
            "one written since is this carry's"
        );
    }

    // 8 December 2026: a second carry pushes again the done
    // file of a session at rest, whose `at` is unchanged, so the word
    // its failed carry left would still answer it once the second went
    // through and the session ran where it went.
    #[test]
    fn a_carry_takes_away_the_words_an_earlier_failure_left_and_nothing_else() {
        let quest = "QEST-20261115-HARBOR";
        let (_dir, places) = places_holding(quest);
        let mut hands = hands_over(&places, quest);
        let handover = hands.handover.clone();
        fs::create_dir_all(handover.join("s-folder.carry-failed.json")).expect("a folder");
        for name in [
            "s-rested.done.json",
            "s-rested.carry-failed.json",
            "s-gone.carry-failed.json",
            "s-rested.started",
            "s-rested.cell.json",
        ] {
            fs::write(handover.join(name), "{}").expect("a file");
        }
        words_forgotten_of(&mut hands, &["s-folder", "s-gone", "s-rested"]);
        let mut left: Vec<String> = fs::read_dir(&handover)
            .expect("it lists")
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect();
        left.sort();
        assert_eq!(
            left,
            [
                "s-folder.carry-failed.json",
                "s-rested.cell.json",
                "s-rested.done.json",
                "s-rested.started"
            ],
            "each word is gone, its done file and all else stay"
        );
    }
    /// Has `hands` take away the words an earlier carry that failed
    /// left for the sessions `told`, as a carry does of those whose
    /// done files it holds.
    fn words_forgotten_of(hands: &mut super::Through, told: &[&str]) {
        let told: BTreeSet<&str> = told.iter().copied().collect();
        super::Hands::forget_failed(hands, &told);
    }

    #[test]
    fn a_carry_that_starts_only_what_it_told_leaves_every_other_sessions_word() {
        let quest = "QEST-20261115-HARBOR";
        let (_dir, places) = places_holding(quest);
        let mut hands = hands_over(&places, quest);
        let handover = hands.handover.clone();
        fs::create_dir_all(&handover).expect("its handover");
        for name in [
            "s-told.carry-failed.json",
            "s-sibling.carry-failed.json",
            "s-sibling.done.json",
        ] {
            fs::write(handover.join(name), "{}").expect("a file");
        }
        words_forgotten_of(&mut hands, &["s-told"]);
        let mut left: Vec<String> = fs::read_dir(&handover)
            .expect("it lists")
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect();
        left.sort();
        assert_eq!(
            left,
            ["s-sibling.carry-failed.json", "s-sibling.done.json"],
            "the word of the one it told is gone, a sibling's stays"
        );
    }

    /// Whether `hands` find a failed carry's word standing for
    /// `session`, as a carry looks before it starts each.
    fn word_stands(hands: &mut super::Through, session: &str) -> bool {
        super::Hands::failed_stands(hands, session)
    }

    #[test]
    fn a_failed_carrys_word_standing_for_a_session_is_seen_before_its_start() {
        let quest = "QEST-20261115-HARBOR";
        let (_dir, places) = places_holding(quest);
        let mut hands = hands_over(&places, quest);
        let handover = hands.handover.clone();
        fs::create_dir_all(handover.join("s-folder.carry-failed.json")).expect("a folder");
        fs::write(handover.join("s-told.carry-failed.json"), "{}").expect("a word");
        fs::write(handover.join("s-other.done.json"), "{}").expect("a done file");
        assert!(
            word_stands(&mut hands, "s-told"),
            "a word left since it gathered"
        );
        assert!(
            !word_stands(&mut hands, "s-other"),
            "none for one that has only its done file"
        );
        assert!(
            !word_stands(&mut hands, "s-folder"),
            "and a folder at a word's name is none"
        );
    }

    /// Has `hands` hold the done files of `sessions` for their carry
    /// alone, and answers those another holds.
    fn held_alone(hands: &mut super::Through, sessions: &[&str]) -> Vec<String> {
        super::Hands::hold(hands, sessions)
    }

    #[test]
    fn a_done_file_one_carry_holds_is_held_from_every_other_until_it_ends() {
        let quest = "QEST-20261115-HARBOR";
        let (_dir, places) = places_holding(quest);
        let mut first = hands_over(&places, quest);
        let mut second = hands_over(&places, quest);
        fs::create_dir_all(&first.handover).expect("its handover");
        let none = Vec::<String>::new();
        assert_eq!(
            held_alone(&mut first, &["s-told", "s-rested"]),
            none,
            "nothing held either before"
        );
        assert_eq!(
            held_alone(&mut first, &["s-told"]),
            none,
            "and what it holds it holds still"
        );
        assert_eq!(
            held_alone(&mut second, &["s-told", "s-other"]),
            ["s-told"],
            "another carry is told the one it can't hold, and holds the other"
        );
        drop(first);
        assert_eq!(
            held_alone(&mut second, &["s-told", "s-rested"]),
            none,
            "until the first ends"
        );
    }

    /// Asks for the hold on `session`'s done file in `handover`, as a
    /// carry or the node does, and answers it, or none where another
    /// has it.
    fn hold_asked(handover: &Path, session: &str) -> std::io::Result<Option<fs::File>> {
        super::held(handover, session, super::HELD_ASKED)
    }

    // The file a done file is held by stands in a handover the
    // sessions write too: a link at its name was followed and what it
    // led to made and locked, outside the handover, and a pipe there
    // was waited on for good, by a carry and by the node bringing a
    // session back (council 000006 of 9 December 2026).
    #[test]
    fn a_hold_is_asked_of_a_plain_file_alone_and_waits_on_nothing() {
        let quest = "QEST-20261115-HARBOR";
        let (dir, places) = places_holding(quest);
        let handover = hands_over(&places, quest).handover.clone();
        fs::create_dir_all(&handover).expect("its handover");
        let elsewhere = dir.path().join("elsewhere");
        std::os::unix::fs::symlink(&elsewhere, handover.join(".s-link.carry-held"))
            .expect("a link");
        assert!(
            hold_asked(&handover, "s-link").is_err(),
            "a link at its name is no hold"
        );
        assert!(!elsewhere.exists(), "and nothing is made where it leads");
        let stands = dir.path().join("stands");
        fs::write(&stands, "").expect("a file elsewhere");
        std::os::unix::fs::symlink(&stands, handover.join(".s-stands.carry-held")).expect("a link");
        // Locked by this test, so a hold asked of it through the link
        // is told another has it, where one never asked of it errs.
        let locked = fs::File::open(&stands).expect("it opens");
        locked.try_lock().expect("this test alone locks it");
        assert!(
            hold_asked(&handover, "s-stands").is_err(),
            "nor is a link to a file that stands, which is never asked for its lock"
        );
        drop(locked);
        // A second name of a file elsewhere is that file, which
        // others may lock for themselves (council 000007 of 9
        // December 2026).
        fs::hard_link(&stands, handover.join(".s-twin.carry-held")).expect("a second name");
        assert!(
            hold_asked(&handover, "s-twin").is_err(),
            "nor is a second name of a file that stands elsewhere"
        );
        fs::create_dir(handover.join(".s-folder.carry-held")).expect("a folder");
        assert!(
            hold_asked(&handover, "s-folder").is_err(),
            "nor is a folder"
        );
        let pipe = handover.join(".s-pipe.carry-held");
        let made = std::process::Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "a pipe is made");
        let (says, hears) = std::sync::mpsc::channel();
        let asked_in = handover.clone();
        std::thread::spawn(move || {
            let _ = says.send(hold_asked(&asked_in, "s-pipe").is_err());
        });
        assert_eq!(
            hears.recv_timeout(Duration::from_secs(10)),
            Ok(true),
            "and a pipe nobody reads is asked nothing of, waited on by nobody"
        );
        let reading = rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::NONBLOCK;
        let _read = rustix::fs::open(&pipe, reading, rustix::fs::Mode::empty())
            .expect("its other end is read");
        assert!(
            hold_asked(&handover, "s-pipe").is_err(),
            "nor is a pipe somebody reads"
        );
    }

    /// Asks for the hold as [`hold_asked`] does, for `within`.
    fn hold_asked_within(
        handover: &Path,
        session: &str,
        within: Duration,
    ) -> std::io::Result<Option<fs::File>> {
        super::held(handover, session, within)
    }

    // A hold just let go lingers a moment, which is what a hold is
    // asked for again for, and no test let one go as it was asked
    // for: one that gave up at the first ask passed them all (council
    // 000007 of 9 December 2026).
    #[test]
    fn a_hold_let_go_while_it_is_asked_for_is_given() {
        let quest = "QEST-20261115-HARBOR";
        let (_dir, places) = places_holding(quest);
        let handover = hands_over(&places, quest).handover.clone();
        fs::create_dir_all(&handover).expect("its handover");
        let first = hold_asked(&handover, "s-told")
            .expect("it is asked")
            .expect("nothing held it before");
        assert!(
            matches!(
                hold_asked_within(&handover, "s-told", Duration::ZERO),
                Ok(None)
            ),
            "asked once, it is another's"
        );
        let (begun, hears) = std::sync::mpsc::channel();
        let asked_in = handover.clone();
        let asking = std::thread::spawn(move || {
            let _ = begun.send(());
            hold_asked_within(&asked_in, "s-told", Duration::from_secs(60))
        });
        hears.recv().expect("the ask begins");
        // No wait this test rests on: let go sooner, the ask is given
        // the hold all the same, and this only lets it be refused once
        // first, as one that asks once would then answer.
        std::thread::sleep(Duration::from_millis(100));
        drop(first);
        let given = asking.join().expect("the ask ends").expect("it is asked");
        assert!(given.is_some(), "let go as it was asked for, it is given");
    }

    // The file is another account's to hold too, whatever its maker's
    // umask; this shows the mode asked for, and not that a tighter
    // umask is overridden, which is the whole process's to set.
    #[test]
    fn a_hold_is_by_a_file_every_account_may_read() {
        let quest = "QEST-20261115-HARBOR";
        let (_dir, places) = places_holding(quest);
        let handover = hands_over(&places, quest).handover.clone();
        fs::create_dir_all(&handover).expect("its handover");
        let _held = hold_asked(&handover, "s-told").expect("it is asked");
        let mode = fs::metadata(handover.join(".s-told.carry-held"))
            .expect("its file is made")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o644, "read by all, written by its maker");
    }

    // A carry kept every hold until it ended, through its waits for
    // its sessions to close here and run there, long after each done
    // file's mark kept every carry from it: a carry taken meanwhile
    // of a session carried again, or of the whole quest, failed at
    // its push (council 000007 of 9 December 2026).
    #[test]
    fn a_carry_lets_a_done_file_go_once_its_start_is_marked() {
        let quest = "QEST-20261115-HARBOR";
        let (_dir, places) = places_holding(quest);
        let mut hands = hands_over(&places, quest);
        let handover = hands.handover.clone();
        fs::create_dir_all(&handover).expect("its handover");
        fs::write(
            handover.join("s-told.done.json"),
            r#"{"session": "s-told"}"#,
        )
        .expect("a done file");
        assert_eq!(
            held_alone(&mut hands, &["s-told", "s-rested"]),
            Vec::<String>::new(),
            "it holds both"
        );
        let done = super::Done {
            session: "s-told".to_owned(),
            started_before: None,
        };
        super::Hands::started(&mut hands, &done, "tern").expect("its start is marked");
        assert!(
            hold_asked(&handover, "s-told")
                .expect("it is asked")
                .is_some(),
            "one marked as started from is let go: its mark keeps every carry from it"
        );
        assert!(
            hold_asked(&handover, "s-rested")
                .expect("it is asked")
                .is_none(),
            "and one it has yet to start from is held still"
        );
    }

    // The mark counted for good, and then for any time yet to come:
    // one dated ahead by a writer of the handover kept a done file
    // from every carry until its date (a reader's row of 9 December
    // 2026). And nothing held the five minutes to five.
    #[test]
    fn a_mark_a_session_was_brought_back_by_counts_five_minutes_either_way() {
        let quest = "QEST-20261115-HARBOR";
        let (_dir, places) = places_holding(quest);
        let handover = hands_over(&places, quest).handover.clone();
        fs::create_dir_all(&handover).expect("its handover");
        let done = handover.join("s-back.done.json");
        fs::write(&done, r#"{"session": "s-back"}"#).expect("a done file");
        brought_back(&handover, "s-back");
        let minute = Duration::from_secs(60);
        let now = SystemTime::now();
        let dated = |file: &Path, at: SystemTime| {
            fs::File::options()
                .write(true)
                .open(file)
                .and_then(|file| file.set_modified(at))
                .expect("its time is set");
        };
        dated(&done, now - minute * 10);
        let mark = handover.join("s-back.carry-back");
        let none = Vec::<String>::new();
        dated(&mark, now - minute * 4);
        assert_eq!(super::unstarted_in(&handover), none, "kept four minutes on");
        dated(&mark, now - minute * 6);
        assert_eq!(
            super::unstarted_in(&handover),
            ["s-back"],
            "and a carry's again six minutes on"
        );
        dated(&mark, now + minute * 4);
        assert_eq!(
            super::unstarted_in(&handover),
            none,
            "kept where the clock reads a little behind its writing"
        );
        dated(&mark, now + minute * 6);
        assert_eq!(
            super::unstarted_in(&handover),
            ["s-back"],
            "and a carry's where it is dated further ahead than it could count"
        );
    }

    // Another account's carry, or the node, may have made the file
    // first, which this one then can't write.
    #[test]
    fn a_hold_whose_file_cant_be_written_is_held_as_read() {
        let quest = "QEST-20261115-HARBOR";
        let (_dir, places) = places_holding(quest);
        let handover = hands_over(&places, quest).handover.clone();
        fs::create_dir_all(&handover).expect("its handover");
        let theirs = handover.join(".s-theirs.carry-held");
        fs::write(&theirs, "").expect("the file another made");
        fs::set_permissions(&theirs, fs::Permissions::from_mode(0o444)).expect("read alone");
        let first = hold_asked(&handover, "s-theirs").expect("it is asked");
        assert!(first.is_some(), "it is held though it can't be written");
        let second = hold_asked(&handover, "s-theirs").expect("it is asked again");
        assert!(second.is_none(), "and held from every other so");
    }

    // A handover that takes no hold stops no carry: one whose hold
    // can't be asked for is carried as every one was before.
    #[test]
    fn a_done_file_whose_hold_cant_be_asked_for_is_left_to_its_carry() {
        let quest = "QEST-20261115-HARBOR";
        let (_dir, places) = places_holding(quest);
        let mut first = hands_over(&places, quest);
        let mut second = hands_over(&places, quest);
        fs::create_dir_all(first.handover.join(".s-odd.carry-held")).expect("a folder");
        assert_eq!(
            held_alone(&mut first, &["s-told"]),
            Vec::<String>::new(),
            "one carry holds a done file"
        );
        assert_eq!(
            held_alone(&mut second, &["s-odd", "s-told"]),
            ["s-told"],
            "another is told of that one, and not of the one nobody can hold"
        );
    }

    /// Marks `session`'s done file in `handover` as the one its
    /// session was brought back here from.
    fn brought_back(handover: &Path, session: &str) {
        super::mark_back(handover, session, "skiff").expect("it is marked");
    }

    #[test]
    fn a_done_file_its_session_was_brought_back_from_is_started_from_by_no_carry() {
        let quest = "QEST-20261115-HARBOR";
        let (_dir, places) = places_holding(quest);
        let handover = hands_over(&places, quest).handover.clone();
        fs::create_dir_all(&handover).expect("its handover");
        let write = |session: &str| {
            let done = format!(r#"{{"session": "{session}"}}"#);
            fs::write(handover.join(format!("{session}.done.json")), done).expect("a done file");
        };
        write("s-back");
        write("s-rested");
        brought_back(&handover, "s-back");
        assert_eq!(
            super::unstarted_in(&handover),
            ["s-rested"],
            "one its session runs here again from is no carry's to start"
        );
        assert!(
            handover.join("s-back.carry-back").exists(),
            "its mark stands, to be set back"
        );
        // Carried again, it writes its done file afresh, newer than
        // the mark, which is set back so no clock's grain hides it.
        if let Ok(mark) = fs::File::options()
            .write(true)
            .open(handover.join("s-back.carry-back"))
        {
            let before = SystemTime::now() - Duration::from_secs(10);
            mark.set_modified(before).expect("its time is set back");
        }
        write("s-back");
        assert_eq!(
            super::unstarted_in(&handover),
            ["s-back", "s-rested"],
            "and one written since is carried as any"
        );
    }

    // A session brought back whose log never opened here, its start
    // refused or its program gone at once, had its done file kept
    // from every carry for good by the mark, so a carry taken again
    // started nothing of it.
    #[test]
    fn a_done_file_its_session_never_opened_here_from_is_a_carrys_again() {
        let quest = "QEST-20261115-HARBOR";
        let (_dir, places) = places_holding(quest);
        let handover = hands_over(&places, quest).handover.clone();
        fs::create_dir_all(&handover).expect("its handover");
        let done = handover.join("s-back.done.json");
        fs::write(&done, r#"{"session": "s-back"}"#).expect("a done file");
        brought_back(&handover, "s-back");
        assert_eq!(
            super::unstarted_in(&handover),
            Vec::<String>::new(),
            "marked this minute, it is no carry's to start"
        );
        let set_back = |path: &Path, hours: u64| {
            let before = SystemTime::now() - Duration::from_secs(hours * 3600);
            fs::File::options()
                .write(true)
                .open(path)
                .and_then(|file| file.set_modified(before))
                .expect("its time is set back");
        };
        set_back(&done, 2);
        set_back(&handover.join("s-back.carry-back"), 1);
        assert_eq!(
            super::unstarted_in(&handover),
            ["s-back"],
            "an hour on its done file still stands, so the session never opened \
             here from it, and a carry starts it as any"
        );
    }
}
