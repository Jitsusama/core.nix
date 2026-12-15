//! What this machine's node lists of the session a join joins: the
//! session a waiting join follows ([`SessionListed`]), where it went
//! ([`Moved`]), the watch of the node that says so ([`watched`]),
//! and the words the node says reach it now ([`reached_now`],
//! [`led_on`]).

use std::path::Path;
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _};

use super::carries::{Carried, carried};
use super::{Led, Still, Target, kept_alive, still};
use crate::hold;
use crate::record::{Session, State};
use crate::wire::{Event, Reply, Request, Response};

/// The session a join that waits last saw listed in the hold it
/// joins: what it follows, should this machine's node come to list
/// that id on another machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SessionListed {
    /// Its id, which a carry keeps.
    pub(super) id: String,
    /// Its title, or else the id of the hold it was seen in.
    pub(super) name: String,
    /// The machine it moved to that the node gave no words to join it
    /// on, once that is said, so it is said once.
    pub(super) unreached: Option<String>,
}

/// A session this machine's node lists on another machine than the
/// one its join joins it on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Moved {
    /// Its title there, or else what it went by before.
    pub(super) name: String,
    /// The machine it is listed on.
    pub(super) to: String,
    /// The node's own words that join it there from a terminal here;
    /// none where the node says none that do.
    pub(super) words: Option<Vec<String>>,
}

/// What became of the session a join waits to join.
pub(super) enum Leaves {
    /// It left: what to say of it.
    Left(String),
    /// The node lists it on another machine: where, and the account
    /// the system says what said so runs as, none where it says none.
    Moved(Moved, Option<u32>),
}

/// What became of the session `target` on `on`, once this machine's
/// node, watched at `node`, says it has left or lists it on another
/// machine: its `session` is kept as it is seen, for the watches after
/// this one, and `sees` is told each session seen there that is
/// another than the one in hand ([`watched`]). It has left once it
/// is listed as ended, or listed and
/// then no more for `returns` with no carry said to take it from
/// `on` ([`carried`]). A node says a session of another machine no
/// more once it has ended, while it runs on where that machine's
/// node was replaced and the session has not yet said its presence
/// to the new one, and while a carry takes it elsewhere: one listed
/// again within `returns` has not left. It costs no ask while it
/// waits: the node says each change as it comes, to each join that
/// waits, of every session it lists. A node that went, or that let
/// the watch fall behind, is watched again after `again`, as one
/// that may know nothing of the session: started again, it lists no
/// session of another machine until its link carries it, so a
/// session that ended while no watch stood is never said to have
/// left. One that serves no watch here is asked no more, and nothing
/// is learnt.
pub(super) async fn leaves(
    node: &Path,
    on: &str,
    target: &Target,
    session: &mut Option<SessionListed>,
    (again, returns): (Duration, Duration),
    mut sees: impl FnMut(&SessionListed),
) -> Leaves {
    loop {
        match watched(node, on, target, session, returns, &mut sees).await {
            Watched::Left(said) => return Leaves::Left(said),
            Watched::Moved(moved, by) => return Leaves::Moved(moved, by),
            Watched::Unserved => return std::future::pending().await,
            Watched::Went => tokio::time::sleep(again).await,
        }
    }
}

/// What `watching`, a watch of the node that has not ended, comes
/// to by what its node has said already, none where that ends
/// nothing: the watch is read once more, after the runtime has
/// looked at what came. The runtime a join runs on, of one thread,
/// marks a socket as holding something between a task's turns and
/// never within one, and a socket not so marked is not read, while
/// a hold's record is read as it stands: a join held up inside one
/// turn, its node answering and its window opening meanwhile,
/// found the window open with the listing unread in the socket,
/// and went on knowing no session (2 of 1800 runs of the window
/// cases, 10 December 2026). Yielding ends the turn
/// ([`tokio::task::yield_now`]), and that runtime, as built here,
/// looks at its sockets before this task has another: it promises
/// no such thing, so a case holds it to it
/// (`a_window_found_open_finds_the_session_its_node_listed_already`).
/// It waits on nothing: what lies in the socket by then is read,
/// and a node that has not said its listing yet, having said
/// nothing or its answer alone, is not waited for.
pub(super) async fn said_already<T>(
    watching: std::pin::Pin<&mut impl Future<Output = T>>,
) -> Option<T> {
    tokio::task::yield_now().await;
    tokio::select! {
        biased;
        ended = watching => Some(ended),
        () = std::future::ready(()) => None,
    }
}

/// How a watch of the node ended.
pub(super) enum Watched {
    /// The session left: what to say of it, by its title or else its
    /// id.
    Left(String),
    /// The node lists the session on another machine: where, and
    /// the account the system says the watch's far end runs as.
    Moved(Moved, Option<u32>),
    /// The node, or the watch, went.
    Went,
    /// The node answered the ask otherwise than by watching.
    Unserved,
}

/// What a node's watch says, line by line.
pub(super) type Says = tokio::io::Lines<tokio::io::BufReader<tokio::net::unix::OwnedReadHalf>>;

/// A watch that began ([`watch_of`]): what it says, the half its ask
/// was written to, and the account its far end runs as.
type Watching = (Says, tokio::net::unix::OwnedWriteHalf, Option<u32>);

/// Asks the node at `node` for a watch of its sessions: what it says
/// from then on, with the half the ask was written to and the
/// account the system says the far end of that connection runs as
/// (none where it says none), or else how the watch ended before it
/// began. The account is read of the connection and not of a path,
/// which can name another socket by the time it is connected to.
pub(super) async fn watch_of(node: &Path) -> Result<Watching, Watched> {
    let Ok(stream) = tokio::net::UnixStream::connect(node).await else {
        return Err(Watched::Went);
    };
    let by = stream.peer_cred().ok().map(|far| far.uid());
    let (reading, mut writing) = stream.into_split();
    let watch = Request::Watch {
        groups: None,
        recent: 0,
    };
    let Ok(mut ask) = serde_json::to_vec(&watch) else {
        return Err(Watched::Unserved);
    };
    ask.push(b'\n');
    if writing.write_all(&ask).await.is_err() {
        return Err(Watched::Went);
    }
    let mut lines = tokio::io::BufReader::new(reading).lines();
    let Ok(Some(first)) = lines.next_line().await else {
        return Err(Watched::Went);
    };
    if !matches!(
        serde_json::from_str::<Reply>(&first),
        Ok(Ok(Response::Watching))
    ) {
        return Err(Watched::Unserved);
    }
    Ok((lines, writing, by))
}

/// Watches the node at `node` until it says the session `target` on
/// `on` has left, listed as ended or listed no more for `returns`
/// with no carry taking it, or lists the session last seen there,
/// `session`, on another machine; or until the watch ends. A node keeps
/// one record of a session's id, so one it lists elsewhere it lists
/// on `on` no more. Every session listed in the hold is kept, since
/// a hold may come to run another: the hold is left only once none
/// is listed there. Each time what the node says leaves `session` a
/// session of another id than it was, `sees` is told that session:
/// the one a join goes by from then on.
async fn watched(
    node: &Path,
    on: &str,
    target: &Target,
    session: &mut Option<SessionListed>,
    returns: Duration,
    sees: &mut impl FnMut(&SessionListed),
) -> Watched {
    // The half written to is kept: letting it go would end the watch.
    let (mut lines, _asks, by) = match watch_of(node).await {
        Ok(watch) => watch,
        Err(ended) => return ended,
    };
    let mut listed = Listed {
        by,
        ..Listed::default()
    };
    loop {
        let line = match listed.due() {
            None => Some(lines.next_line().await),
            Some(at) => tokio::select! {
                // What the node said first is read first.
                biased;
                line = lines.next_line() => Some(line),
                () = tokio::time::sleep_until(at) => None,
            },
        };
        let Some(line) = line else {
            match listed.comes_due(node, on, session, returns).await {
                Some(ended) => return ended,
                None => continue,
            }
        };
        let Ok(Some(line)) = line else {
            return Watched::Went;
        };
        // An event this build can't read is of nothing it waits for.
        let Ok(event) = serde_json::from_str::<Event>(&line) else {
            continue;
        };
        let was = session.as_ref().map(|session| session.id.clone());
        let ended = listed.hears(event, on, target, session, returns);
        if let Some(seen) = session
            .as_ref()
            .filter(|seen| was.as_ref() != Some(&seen.id))
        {
            sees(seen);
        }
        if let Some(ended) = ended {
            return ended;
        }
    }
}

/// Told a session a watch came to see, by a join that waits for a
/// window: it keeps nothing as it is heard ([`watched`]), and
/// what it saw as a window opens.
pub(super) fn keeps_none_yet(_: &SessionListed) {}

/// How long a session this machine's node lists no more has to be
/// listed again before a join that waits for a window takes it to
/// have ended, where no carry is said to take it elsewhere: ten
/// minutes. A node lists a session no more once it has ended, while
/// its machine's node is replaced under it, and while a carry takes
/// it to another machine, whose node lists it only once its trees
/// have arrived and it has been taken up there, minutes on. An idle
/// join kept ten minutes after a session truly ended costs nothing
/// its person feels; a hold ended under a session that still runs is
/// the one way left to it gone, which they do.
pub const LEFT_AFTER: Duration = Duration::from_secs(600);

/// The part of that wait a session must stand listed on another
/// machine, and none in its hold, before a join that waits follows
/// it there: a three-hundredth, two seconds of the ten minutes. A
/// node says each session's change by itself, so one that lists a
/// session elsewhere may come a moment before one that lists it in
/// its hold again, as where a carry started its arrival and failed
/// after; whatever is said inside that time is read first. It runs
/// from when the session was first listed so: a later change of it
/// there that leaves its title and the words that join it as they
/// were begins nothing again.
pub(super) const FOLLOWED_AFTER_PART: u32 = 300;

/// What one watch keeps of the hold it watches.
#[derive(Default)]
struct Listed {
    /// The ids of the sessions the node lists in the hold now.
    here: Vec<String>,
    /// Once it lists none there, when the last is taken to have left.
    leaves_at: Option<tokio::time::Instant>,
    /// Where the seat is listed instead, and when it has stood so
    /// long enough to be followed there ([`FOLLOWED_AFTER_PART`]).
    moves: Option<(Moved, tokio::time::Instant)>,
    /// The account the system says what it watches runs as, none
    /// where it says none: said with a move, for the join to judge.
    by: Option<u32>,
}

impl Listed {
    /// When this watch next acts with nothing said, if it does.
    fn due(&self) -> Option<tokio::time::Instant> {
        let moves = self.moves.as_ref().map(|(_, at)| *at);
        [self.leaves_at, moves].into_iter().flatten().min()
    }

    /// Keeps where the seat is listed instead, to be followed there
    /// at `follows_at` unless it stood listed so already, when it is
    /// followed when it was to be.
    fn stands(&mut self, moved: Option<Moved>, follows_at: tokio::time::Instant) {
        let stood = self.moves.take();
        self.moves = moved.map(|moved| {
            let since = stood.filter(|(was, _)| *was == moved);
            let at = since.map_or(follows_at, |(_, at)| at);
            (moved, at)
        });
    }

    /// Takes what the node said of the sessions it lists, the hold
    /// being `target` on `on` and `seen` the session last seen there:
    /// how the watch ends by it, where it does.
    fn hears(
        &mut self,
        event: Event,
        on: &str,
        target: &Target,
        seen: &mut Option<SessionListed>,
        returns: Duration,
    ) -> Option<Watched> {
        let now = tokio::time::Instant::now();
        let follows_at = now + returns / FOLLOWED_AFTER_PART;
        // Whether the hold was left by what was said, and the name of
        // a session listed there as ended.
        let (emptied, mut ended) = (!self.here.is_empty(), None);
        match event {
            Event::SessionsChanged { sessions } => {
                self.here.clear();
                for session in &sessions {
                    match still(std::slice::from_ref(session), on, target) {
                        Still::Runs(name) => {
                            self.here.push(session.id.clone());
                            *seen = Some(SessionListed::of(&session.id, name));
                        }
                        Still::Ended(name) => ended = Some(name),
                        Still::Unknown => {}
                    }
                }
                let moved = seen.as_ref().and_then(|seen| seen.moved(&sessions, on));
                self.stands(moved, follows_at);
            }
            Event::SessionChanged { session } => {
                match still(std::slice::from_ref(&session), on, target) {
                    Still::Runs(name) => {
                        self.here.retain(|id| *id != session.id);
                        self.here.push(session.id.clone());
                        *seen = Some(SessionListed::of(&session.id, name));
                    }
                    Still::Ended(name) => {
                        self.here.retain(|id| *id != session.id);
                        ended = Some(name);
                    }
                    Still::Unknown if session.machine != on => {
                        self.here.retain(|id| *id != session.id);
                        if let Some(seen) = seen.as_ref().filter(|seen| seen.id == session.id) {
                            let moved = seen.moved(std::slice::from_ref(&*session), on);
                            self.stands(moved, follows_at);
                        }
                    }
                    // Said on its own machine in another hold or in
                    // none: passed over, as one session's change of
                    // that kind always was.
                    Still::Unknown => {}
                }
            }
            Event::SessionForgotten { id } => {
                self.here.retain(|its| *its != id);
                if seen.as_ref().is_some_and(|seen| seen.id == id) {
                    self.moves = None;
                }
            }
            Event::MessagesChanged { .. } | Event::Message { .. } | Event::Otherwise => {
                return None;
            }
        }
        if !self.here.is_empty() {
            // Listed in its hold, a session has neither left nor moved.
            (self.leaves_at, self.moves) = (None, None);
        } else if let Some(name) = ended {
            return Some(Watched::Left(format!("{name} has ended.")));
        } else if emptied {
            // Only a hold the node listed a session in is left so: a
            // watch that begins with none there has seen none leave.
            self.leaves_at.get_or_insert(now + returns);
        }
        None
    }

    /// What a wait that ran out makes of the watch: the seat is
    /// followed where it stood listed on another machine long enough;
    /// and a hold left for `returns` has its session taken to have
    /// ended, unless a carry takes it from `on` or the node at `node`
    /// didn't say, when it is waited for as long again. None where the
    /// watch goes on.
    async fn comes_due(
        &mut self,
        node: &Path,
        on: &str,
        session: &mut Option<SessionListed>,
        returns: Duration,
    ) -> Option<Watched> {
        let now = tokio::time::Instant::now();
        if let Some((moved, _)) = self.moves.take_if(|(_, at)| *at <= now) {
            if let (None, Some(session)) = (&moved.words, session.as_mut()) {
                session.unreached = Some(moved.to.clone());
            }
            return Some(Watched::Moved(moved, self.by));
        }
        if self.leaves_at.is_none_or(|at| at > now) {
            return None;
        }
        let Some(left) = session.as_ref() else {
            self.leaves_at = None;
            return None;
        };
        match carried(node, &left.id, on, None).await {
            Carried::Nowhere => Some(Watched::Left(listed_no_more(&left.name, on))),
            Carried::Taken { .. } | Carried::Unheard => {
                self.leaves_at = Some(tokio::time::Instant::now() + returns);
                None
            }
        }
    }
}

/// What a join that waits says of the session `name`, which the node
/// has listed on `on` no more for as long as it is given to return.
fn listed_no_more(name: &str, on: &str) -> String {
    format!("{name} is listed on {on} no more, so it is taken to have ended.")
}

impl SessionListed {
    /// The session `id`, going by `name`.
    pub(super) fn of(id: &str, name: String) -> Self {
        Self {
            id: id.to_owned(),
            name,
            unreached: None,
        }
    }

    /// Where `sessions` list this session, by its id, on another
    /// machine than `on` and not as ended: the machine and the node's
    /// words that join it there, where they are a join of the hold it
    /// is listed in on that machine ([`joins_on`]). None where it is
    /// not listed so, and where no such words are said of a machine
    /// that was already said to have none, so each is said once.
    pub(super) fn moved(&self, sessions: &[Session], on: &str) -> Option<Moved> {
        let there = sessions
            .iter()
            .find(|session| session.id == self.id && session.machine != on)?;
        let parked = there.presence.get("state").and_then(Value::as_str) == Some("parked");
        if there.state == State::Ended && !parked {
            return None;
        }
        let joins = |words: &Vec<String>| {
            let held = there.held.as_deref();
            held.is_some_and(|held| joins_on(words, &there.machine, held))
        };
        let words = there.attach.clone().filter(joins);
        if words.is_none() && self.unreached.as_deref() == Some(&there.machine) {
            return None;
        }
        let title = there.title.as_deref().map(str::trim);
        let name = title.filter(|title| !title.is_empty());
        Some(Moved {
            name: name.unwrap_or(&self.name).to_owned(),
            to: there.machine.clone(),
            words,
        })
    }
}

/// Whether `words` are a join, from a terminal here, of the session
/// held as `held` on the machine `on`, as a node serves one
/// ([`served`](super::served)): what follows their first `attach` is `--on`, that
/// machine and that hold, with words after a `--`, which the join
/// runs here to reach it. This holds their shape alone. What keeps
/// another's text from a hold is that a node builds the words itself
/// for every session it lists in a hold, one in a pi host that a
/// holder joins among them: it says a session's own text, which may
/// spell anything at all, only of one in a pi host on its own
/// machine that it lists in no hold, so words are taken only of a
/// listing that says a hold ([`SessionListed::moved`]). The words after the
/// `--` are then the node's own, by which it reaches that machine.
/// The program the words name first is not taken: a hold that
/// follows goes on running its own ([`Over::follows`](super::Over::follows)).
fn joins_on(words: &[String], on: &str, held: &str) -> bool {
    reaching(words, on, held).is_some()
}

/// The words after the `--` of `words`, which a join runs here to
/// reach the machine `on`, where `words` are a join of the session
/// held as `held` there ([`joins_on`]); none where they are not.
fn reaching<'words>(words: &'words [String], on: &str, held: &str) -> Option<&'words [String]> {
    let joins = words.iter().position(|word| word == "attach")?;
    let after = words.get(joins + 1..)?;
    let named = matches!(
        after,
        [flag, machine, its, ..] if flag == "--on" && machine == on && its == held
    );
    let ends = after.iter().position(|word| word == "--")?;
    let reaching = after.get(ends + 1..)?;
    (named && !reaching.is_empty()).then_some(reaching)
}

/// The words `sessions`, the node's, say reach the session `target`
/// names on `on` from a terminal here now, kept alive and bound in
/// connecting as a join's own are ([`kept_alive`]): what follows the
/// `--` of the join the node serves for it. They are the node's own
/// answer at its own socket, built by the way it reaches that
/// machine as it answers, so a node started again with another
/// provider says that one's. None where the node lists no such
/// session; where it says no words for it, as while no link of its
/// own reaches the machine; where the words are no join of that
/// hold on that machine ([`reaching`]), which leaves out all a
/// session could spell itself; and for a session joined by its host
/// and conversation, which keeps the words it was given, as a join
/// through a room does ([`Takes`](super::Takes)).
pub(super) fn reached_now(sessions: &[Session], on: &str, target: &Target) -> Option<Vec<String>> {
    let Target::Held(held) = target else {
        return None;
    };
    let session = sessions
        .iter()
        .find(|session| session.machine == on && target.is(session))?;
    let reaching = reaching(session.attach.as_deref()?, on, held)?;
    Some(kept_alive(reaching.to_vec()))
}

/// Where `sessions`, the node's, lead a join of `target` on `on`
/// whose hold they list no session in: the one session they list on
/// `on` as having stood in that hold before
/// ([`Session::held_before`]), by the hold it stands in now and the
/// words that reach it there, kept alive as a join's own are
/// ([`reached_now`]). None for a join by host and conversation;
/// where a session listed on `on` stands in the hold named,
/// whatever they say of its running; where no session there says
/// the hold or more than one does, since a hold held one session
/// and two that say it leave nothing to choose by; where the one
/// that does stands in no hold, or in one whose id no holder could
/// have ([`hold::is_an_id`]); and where they say no words for it,
/// or words that are no join of that hold on that machine
/// ([`reaching`]), which leaves out all a session could spell
/// itself.
pub(super) fn led_on(
    sessions: &[Session],
    on: &str,
    target: &Target,
) -> Option<(Led, Vec<String>)> {
    let Target::Held(was) = target else {
        return None;
    };
    let there = || sessions.iter().filter(|session| session.machine == on);
    if there().any(|session| target.is(session)) {
        return None;
    }
    let mut stood = there().filter(|session| session.held_before.contains(was));
    let (session, None) = (stood.next()?, stood.next()) else {
        return None;
    };
    let now = session.held.as_deref().filter(|now| hold::is_an_id(now))?;
    let reaching = reaching(session.attach.as_deref()?, on, now)?;
    let title = session.title.as_deref().map(str::trim);
    let led = Led {
        was: was.clone(),
        now: now.to_owned(),
        name: title
            .filter(|title| !title.is_empty())
            .unwrap_or(now)
            .to_owned(),
    };
    Some((led, kept_alive(reaching.to_vec())))
}
