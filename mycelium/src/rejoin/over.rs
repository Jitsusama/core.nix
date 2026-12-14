//! A join run from a terminal here ([`Over`]): the words it runs,
//! the window it waits for where it is a hold's own program, how it
//! follows its session where this machine's node says it moved, and
//! how it outwaits a carry that took its session away.

use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::carries::{Carried, carried, carried_line, carried_no_more, listed_nowhere};
use super::hung::{hung_up, terminal_hung_up};
use super::listed::{Leaves, Moved, SessionListed, keeps_none_yet, leaves, said_already};
use super::terminal::keys_come_as_typed;
use super::told::Told;
use super::waited::{came, heard_or};
use super::windows::{Elsewhere, Windows, joins_line, keeps, spread, waits_line};
use super::{ACTS, HUNG_UP, Joining, Target, Waits};
use crate::hold;

/// A join run from this terminal by `words`, asking the node at `node`
/// whether the session `target` still runs on `on`.
pub struct Over {
    /// The words that join it, as SSH to its machine.
    pub words: Vec<String>,
    /// This machine's node's socket.
    pub node: PathBuf,
    /// The machine it runs on.
    pub on: String,
    /// Which session it is.
    pub target: Target,
    /// The codes a try ends with that close the window whatever the
    /// node says of the session, as one that says it was asked wrongly:
    /// asked again, it would end the same.
    pub closes: Vec<i32>,
    /// The terminals joined to the hold this join is the program of,
    /// which it joins only while there is one; none for a join that
    /// is no hold's program, which joins whoever is at it or not.
    pub windows: Option<Windows>,
    /// How long after this machine's node went it is watched again,
    /// by a join that waits for a window; and, with a part of it
    /// more, by one that has a window and knows no session yet
    /// ([`Windows::learns`]).
    pub watches_again: Duration,
    /// How long a session the node lists no more has to be listed
    /// again before a join that waits for a window takes it to have
    /// left.
    pub returns_within: Duration,
    /// The words this machine's node last said reach the session
    /// from here ([`reached_now`](super::listed::reached_now)), heard as the join asked whether
    /// it still runs and taken by the try that follows; none until
    /// it says some, and none once they are taken.
    pub reached: Option<Vec<String>>,
    /// How far it takes the words said at `node`, where it would
    /// else run the words it was given at every try.
    pub takes: Takes,
    /// This machine's node told which window here the join is in, for
    /// as long as it stands ([`tells`](super::told::tells)); none where its terminal says
    /// no window, as a hold's program's never does.
    pub told: Option<Told>,
    /// The words taken of the node last that started no program
    /// here, as where they name one this terminal can't find: they
    /// are taken no more while the node says the same, the words
    /// run before them standing.
    pub unstarted: Option<Vec<String>>,
    /// The account this join runs as. What answers at `node` is taken
    /// at its word, for the words that join the session from here,
    /// only where the system says the far end of the connection it
    /// answered on runs as this account; judged at each taking, of
    /// the connection the words came by. Whether the session still
    /// runs is read of any account's, as ever.
    pub account: u32,
}

/// How far a join takes the words that what answers at its node's
/// socket says reach its session from here. Either way it takes them
/// only of a connection whose far end the system says runs as the
/// join's own account ([`Over::account`]): what a folder's path
/// says of a socket says nothing of what is connected to there, and
/// another account could else name a program run as this one
/// (our council 000103 of 9 December 2026).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// At each try, from the first that follows words other than
    /// those it ran last, and where its session moved to another
    /// machine.
    AtEachTry,
    /// Only where its session moved to another machine. Every try
    /// at the machine it joins runs the words it was given, as a
    /// join through a room does: the way to the room may stand where
    /// no link of the node's own reaches the session's machine, and
    /// the node says no words once that link goes, so a way swapped
    /// for them would leave the window on words that reach nothing.
    WhereItMoved,
}

/// What a join given no words fails with.
pub(super) fn no_words() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "no words to join it by")
}

/// The program `words` name, started with the rest of them as a
/// join's own: Ctrl+C drops a join midway, and what it started goes
/// with it, so none is left behind.
pub(super) fn started(words: &[String]) -> io::Result<tokio::process::Child> {
    let (program, arguments) = words.split_first().ok_or_else(no_words)?;
    tokio::process::Command::new(program)
        .args(arguments)
        .kill_on_drop(true)
        .spawn()
}

/// How a join's wait for the words it ran ended.
pub(super) enum Stopped {
    /// They ended, so.
    Ended(std::process::ExitStatus),
    /// The last window joined to the hold closed.
    Closed,
    /// The terminal this process reads hung up.
    HungUp,
    /// The node listed the session on another machine and the hold
    /// was named the words that join it there, the words ended.
    Followed,
}

/// How a join's wait for a window ended.
enum Waited {
    /// A terminal joined its hold.
    Opened,
    /// The node said what became of its session.
    Left(Leaves),
    /// Its own terminal hung up.
    HungUp,
}

/// How many asks in a row, each after a try that dropped, the node
/// answers with no session running in the hold joined before a
/// session it lists on another machine with no carry on record is
/// followed there: two, so one listing read between a session's
/// going and its coming back moves no window.
const GONE_AT: u32 = 2;

impl Over {
    /// Waits, where this join is its hold's program and no terminal
    /// is joined to that hold, until one is, saying so before and
    /// after; or until this machine's node says the session has left,
    /// answering the code the join then ends with: a join that isn't
    /// there hears of no end from the session's machine. Or until its
    /// own terminal has hung up ([`terminal_hung_up`]), which ends it
    /// with [`HUNG_UP`] and nothing said, nobody being there to read.
    pub(super) async fn waits_for_a_window(&mut self) -> Option<i32> {
        let mut windows = self.windows.take()?;
        if !std::mem::replace(&mut windows.judged, true) && !windows.counts().await {
            // Let go for good: this join is no counted hold's own.
            return None;
        }
        let ended = if windows.open() {
            None
        } else {
            let on = self.on.clone();
            windows.learns_no_more();
            self.reset();
            self.say(&waits_line(&on));
            // The join this one was started in place of may have seen
            // it: one a carry took while a terminal was joined is
            // followed by the id that join kept.
            let kept = windows.kept(&on, &self.target);
            let before = kept.as_ref().map(|session| session.id.clone());
            let mut session = windows.session.take().or(kept);
            // Whether the node is still watched: no longer once this
            // hold couldn't be pointed where its session went.
            let mut watches = true;
            let ended = loop {
                let waited = {
                    let waits = (self.watches_again, self.returns_within);
                    let leaving = async {
                        if watches {
                            let unkept = keeps_none_yet;
                            leaves(&self.node, &on, &self.target, &mut session, waits, unkept).await
                        } else {
                            std::future::pending().await
                        }
                    };
                    tokio::pin!(leaving);
                    tokio::select! {
                        // What the node has already said is read
                        // before a window is looked for, and once
                        // more as one is found open, the runtime
                        // having looked at what came since
                        // ([`said_already`]): a window that opens
                        // once the node's listing has come finds
                        // its session seen. One that opens before
                        // it finds a join that knows none, which
                        // the try that follows watches for
                        // ([`Windows::learns`]) or, going by one
                        // kept before, hears of by its own watch
                        // and keeps then ([`Self::runs_watched`]).
                        biased;
                        left = &mut leaving => Waited::Left(left),
                        () = windows.turns(true) => match said_already(leaving).await {
                            Some(left) => Waited::Left(left),
                            None => Waited::Opened,
                        },
                        () = terminal_hung_up() => Waited::HungUp,
                    }
                };
                match waited {
                    Waited::Opened => {
                        self.say(&joins_line(&on));
                        break None;
                    }
                    Waited::HungUp => break Some(HUNG_UP),
                    Waited::Left(Leaves::Left(said)) => {
                        self.say(&said);
                        break Some(0);
                    }
                    Waited::Left(Leaves::Moved(moved, by)) => {
                        if self.follows(&moved, by) {
                            break Some(hold::holder::PARKED);
                        }
                        watches = moved.words.is_none();
                    }
                }
            };
            // Kept for the join started once the window that opened
            // has gone; a hold that ends here keeps nothing.
            let seen = session.as_ref().map(|session| &session.id);
            if let Some(seen) =
                seen.filter(|seen| ended.is_none() && before.as_ref() != Some(*seen))
            {
                // One that can't be written is written again
                // after the join's wait, by the task the try that
                // follows begins ([`Windows::learns`]).
                let _ = keeps(&windows.dir, &windows.id, seen, &on, self.target.id());
            }
            windows.session = session;
            ended
        };
        self.windows = Some(windows);
        ended
    }

    /// Whether this join, waiting in its hold, is handed back to its
    /// holder to be started as the join of its session where it
    /// `moved`, saying so: the node's own words that join it there,
    /// their first replaced by the program this join runs as, named
    /// as what the hold starts next, at once, so the hold's record
    /// says them from then on and every start after is of them
    /// ([`hold::name_own`]). The hold's program so stays the one it
    /// already runs, whatever the words name first, and a build the
    /// node took since is no other program to a hold that waits;
    /// what that program runs to reach the machine are the words
    /// after the `--`. False where the node says no such
    /// words, which is said once for each machine it moves to, the
    /// node watched on for them; where the hold can't be named
    /// them, which is said, the join then waiting for a window as it
    /// was; and where the move was said `by` another account than
    /// this join's, or by one the system says no account of, which
    /// is said the same.
    fn follows(&mut self, moved: &Moved, by: Option<u32>) -> bool {
        let Some(words) = self.may_follow(moved, by) else {
            return false;
        };
        self.say(&format!("{} moved to {}.", moved.name, moved.to));
        self.points(moved, &words)
    }

    /// The words that join the session where it `moved`, where this
    /// join may follow it there, and none where it may not, saying
    /// why: the node says no such words, or the move was said `by`
    /// another account than this join's or by one the system says
    /// no account of ([`Self::follows`]).
    fn may_follow(&mut self, moved: &Moved, by: Option<u32>) -> Option<Vec<String>> {
        let Moved { name, to, words } = moved;
        if by != Some(self.account) {
            let whose = by.map_or_else(
                || "the system says no account of".to_owned(),
                |by| format!("runs as account {by} and not this one's ({})", self.account),
            );
            self.say(&format!(
                "{name} is said to have moved to {to} by what {whose}, so this hold still \
                 joins {}.",
                self.on
            ));
            return None;
        }
        if words.is_none() {
            self.say(&format!(
                "{name} moved to {to}, and this machine's node says no words that join it \
                 there from here."
            ));
        }
        words.clone()
    }

    /// Whether this join's hold is named `words`, their first
    /// replaced by the program this join runs as, as what it starts
    /// next, at once, so that this join ending as a parked program
    /// does starts them in its place ([`Self::follows`]). False
    /// where it can't be, which is said, the session having `moved`
    /// where they join it.
    fn points(&mut self, moved: &Moved, words: &[String]) -> bool {
        let to = &moved.to;
        let own = std::env::args_os().next();
        let own = own.and_then(|program| program.into_string().ok());
        let named = own
            .ok_or_else(|| io::Error::other("this join can't read the program it runs as"))
            .and_then(|own| {
                let rest = words.iter().skip(1).cloned();
                let words: Vec<String> = std::iter::once(own).chain(rest).collect();
                hold::name_own(&words, true)
            })
            .and_then(|named| {
                if named {
                    Ok(())
                } else {
                    Err(io::Error::other("no hold named this join where to say it"))
                }
            });
        match named {
            Ok(()) => {
                // Whatever the node says of the session, this join is done.
                self.closes.push(hold::holder::PARKED);
                true
            }
            Err(error) => {
                self.say(&format!(
                    "This hold couldn't be pointed at {to}, so it still joins {}: {error}.",
                    self.on
                ));
                false
            }
        }
    }

    /// Waits for the words `joined` runs to end, a window on this
    /// hold: until they end, the last window on the hold goes, or
    /// this join's terminal hangs up, as it did before, and now
    /// until this machine's node lists the session on another
    /// machine too. It watches the node meanwhile as a join that
    /// waits for a window does ([`leaves`]), which costs no ask
    /// while nothing changes. Where the session is listed
    /// elsewhere it asks the node's carries, and only where one
    /// takes the session away ([`carried`]), the node said so as
    /// this join's account and gave words that join it there, it
    /// names the hold those words, ends the words it ran
    /// ([`hung_up`]), puts the terminal back and says where the
    /// session went, so its holder starts those words in this
    /// join's place with the window still open. A listing alone
    /// moves no window whose words run: a session's id is its own
    /// presence's word, so a seat on any linked machine that said
    /// the id of a quiet session had that session's live window
    /// hung up and started on the seat's own hold (HBZALA's row of
    /// 10 December 2026). A move not followed is said nothing of,
    /// the words that run owning the terminal, and the node is
    /// watched again after the join's wait, then after twice as
    /// long each time up to as long as a session is given to
    /// return: a carry recorded later is followed then, and so is a
    /// session the node said had left that it lists elsewhere after
    /// (our council 000130). A hold that can't be named the words
    /// says so and is watched no more, its words running on.
    /// A session this watch comes to see in the hold that is
    /// another than the one in hand is kept beside the hold as it
    /// is heard ([`keeps`]): a node answers a watch and then lists
    /// its sessions, so a window can open between the two on a
    /// join that knows none and goes by an older one kept there,
    /// and the seat named that older one for as long as the window
    /// stayed, to whatever join was started in this one's place
    /// (KP0L6A's row of 10 December 2026). One that can't be
    /// written then is written by the try that follows, after its
    /// wait ([`Windows::learns`]). A task still to write the
    /// session this try began with is let go as another is heard,
    /// before that one is written and whether or not the write
    /// lands: it slept on, and woke to write its older session
    /// over the one just kept (our council 000153). So where the
    /// write of the one heard fails, it is written again in this
    /// try only once the join has gone by another and what the
    /// node says leaves it going by that one again: a session is
    /// written each time what the node says leaves the join going
    /// by another than it did (`watched` in `listed.rs`,
    /// [`Windows::keeps_seen`]).
    /// Where the join knows no session and none is kept, the watch
    /// that learns one stands already ([`Windows::learns`]), and
    /// this one begins once that has kept what it listed and ended,
    /// so no join keeps two at once; it begins not at all where
    /// that one kept nothing, as of a node that serves no watch.
    /// What the node says of a session that left ends nothing
    /// here: the words end by it themselves. A watch that ended is
    /// made again after the join's wait and a part of it more that
    /// this process's number sets ([`spread`]), so the windows one
    /// node's going ends the watches of come back over that long.
    pub(super) async fn runs_watched(
        &mut self,
        joined: &mut tokio::process::Child,
        windows: &mut Windows,
    ) -> io::Result<Stopped> {
        let (node, on, target) = (self.node.clone(), self.on.clone(), self.target.clone());
        let again = self.watches_again + spread(self.watches_again);
        let waits = (again, self.returns_within);
        let kept = windows.kept(&on, &target);
        let mut session = windows.session.take().or(kept);
        let mut learning = if session.is_none() {
            windows.learning.take()
        } else {
            None
        };
        // Made once that task is taken, so it lets go none this
        // try waits on, only one left standing beside a session
        // in hand.
        let mut keeps_seen = windows.keeps_seen(&on, &target);
        // When the node is watched next: not while the session is
        // still learnt, nor once the hold couldn't be pointed.
        let mut watches_at = learning.is_none().then(tokio::time::Instant::now);
        // How long it is left unwatched after a watch that ended
        // in nothing followed.
        let mut pause = again;
        let stopped = loop {
            let left = {
                let leaving = async {
                    match watches_at {
                        Some(at) => {
                            tokio::time::sleep_until(at).await;
                            leaves(&node, &on, &target, &mut session, waits, &mut keeps_seen).await
                        }
                        None => std::future::pending().await,
                    }
                };
                let learnt = async {
                    match learning.as_mut() {
                        // However it ended, it watches no more.
                        Some(learning) => {
                            let _ = (&mut learning.task).await;
                        }
                        None => std::future::pending().await,
                    }
                };
                tokio::select! {
                    // An end is read before a move said with it.
                    biased;
                    ended = joined.wait() => break ended.map(Stopped::Ended),
                    () = windows.turns(false) => break Ok(Stopped::Closed),
                    () = terminal_hung_up() => break Ok(Stopped::HungUp),
                    () = learnt => None,
                    left = leaving => Some(left),
                }
            };
            let Some(left) = left else {
                learning = None;
                session = windows.kept(&on, &target);
                watches_at = session.is_some().then(tokio::time::Instant::now);
                continue;
            };
            watches_at = Some(tokio::time::Instant::now() + pause);
            pause = (pause * 2).min(self.returns_within.max(again));
            let Leaves::Moved(moved, by) = left else {
                continue;
            };
            let Some(id) = session.as_ref().map(|session| session.id.clone()) else {
                continue;
            };
            let takes = tokio::select! {
                biased;
                ended = joined.wait() => break ended.map(Stopped::Ended),
                () = windows.turns(false) => break Ok(Stopped::Closed),
                () = terminal_hung_up() => break Ok(Stopped::HungUp),
                takes = carried(&node, &id, &on, Some(&moved.to)) => takes,
            };
            let words = moved.words.as_ref().filter(|_| by == Some(self.account));
            let (true, Some(words)) = (takes.leads_to(&moved.to, self.account), words) else {
                continue;
            };
            if self.points(&moved, words) {
                hung_up(joined).await;
                self.reset();
                self.say(&format!("{} moved to {}.", moved.name, moved.to));
                break Ok(Stopped::Followed);
            }
            watches_at = None;
        };
        windows.session = session;
        if learning.is_some() {
            windows.learning = learning;
        }
        stopped
    }

    /// What a try that ended with `code`, no dropped way's and no
    /// Ctrl+C's, ends with where this join is its hold's own: `code`,
    /// unless this machine's node says a carry takes the session the
    /// join saw from the machine it joins ([`carried`]), asked once.
    /// The far program of a session a carry takes may end before
    /// the node lists it where it went, and a hold that ended then
    /// closed its window on a session that ran on. Where one does,
    /// the join waits for it, its window open ([`Self::awaits_a_carry`]).
    pub(super) async fn outwaits_a_carry(&mut self, code: i32) -> i32 {
        let Some(mut windows) = self.windows.take() else {
            return code;
        };
        let (node, on) = (self.node.clone(), self.on.clone());
        let kept = windows.kept(&on, &self.target);
        let mut session = windows.session.take().or(kept);
        let mut taken = None;
        if let Some(saw) = &session
            && matches!(
                carried(&node, &saw.id, &on, None).await,
                Carried::Taken { .. }
            )
        {
            taken = Some(saw.clone());
        }
        let ended = match taken {
            Some(saw) => {
                self.awaits_a_carry(&mut windows, &mut session, &saw, code)
                    .await
            }
            None => code,
        };
        windows.session = session;
        self.windows = Some(windows);
        ended
    }

    /// Waits, a window on this hold whose words ended with `code`,
    /// for the session it `saw`, which a carry takes, to be listed
    /// where it went, and answers what the join ends with. It says
    /// so ([`carried_line`]) and which keys close the window, hears
    /// them from before it says so, and watches the node as a join
    /// that waits for a window does: once the session is listed on
    /// another machine it follows it there ([`Self::follows`]),
    /// ending as a parked program does, and a session the node says
    /// ended ends it with `code`. Ctrl+C and Ctrl+D end it with
    /// [`INTERRUPTED`](super::INTERRUPTED): a holder's program is sent no signal by its
    /// terminal, so the keys are read ([`Joining::hears`]), the
    /// terminal handing each over as it is typed
    /// ([`keys_come_as_typed`]). The last window going hands the
    /// join back to its holder, where it waits and watches as it
    /// would have; its own terminal's hang-up ends it with
    /// [`HUNG_UP`]. Each is heard while the node is asked, too.
    /// A session its watch comes to see in the hold that is
    /// another than the one in hand is written beside the hold as
    /// it is heard, as a try's watch writes one
    /// ([`Windows::keeps_seen`]), and what was still to write an
    /// older one is let go first, as there. The join ends with
    /// this wait, so no try of it follows to write one that could
    /// not be written. Before, this wait kept none, and a session so
    /// heard was known to the join started next only once its own
    /// node listed it (KP0L6A's row of 10 December 2026).
    ///
    /// The wait has an end. The node's carries are asked again
    /// after the join's wait and its spread, then after twice as
    /// long each time up to as long as a session is given to return,
    /// and last when the wait has stood twice that long and the
    /// spread more, so the windows one node's carries emptied
    /// together ask it last over that long. Once the node says no
    /// carry takes the session, as of one that failed or came back,
    /// the window says so ([`carried_no_more`]); once the wait has
    /// stood that long and none is said to have stopped taking it,
    /// it says the session is listed nowhere ([`listed_nowhere`]);
    /// and where the session moved and can't be followed, why was
    /// said. It then says the keys again and stays until one closes
    /// it, or its last window or its terminal goes, so what it said
    /// can be read: a window that closed itself left nothing to say
    /// which session it had been (Joel, 9 December 2026). One that
    /// said the session is listed nowhere watches the node on as it
    /// stays, at no ask's cost, and follows the session whenever it
    /// is listed: a carry may land later than the wait stood. A
    /// window that so waited is not kept to be joined again by
    /// Return, whatever `code` is.
    async fn awaits_a_carry(
        &mut self,
        windows: &mut Windows,
        session: &mut Option<SessionListed>,
        saw: &SessionListed,
        code: i32,
    ) -> i32 {
        let (node, on, target) = (self.node.clone(), self.on.clone(), self.target.clone());
        // Heard from before anything is said, so a key typed at
        // what is said is never among what is put aside first. The
        // terminal is set here: `hears` sets it only where this
        // join has its windows, and they are lent to this wait.
        keys_come_as_typed();
        let mut pressed = self.hears(Arc::new(AtomicBool::new(false)));
        self.reset();
        self.say(&carried_line(&saw.name, &on));
        self.say(ACTS[1]);
        self.closes.push(code);
        let mut keeps_seen = windows.keeps_seen(&on, &target);
        let again = self.watches_again + spread(self.watches_again);
        let waits = (again, self.returns_within);
        let began = tokio::time::Instant::now();
        let gives_up = began + self.returns_within * 2 + spread(self.watches_again);
        let mut wait = again;
        let mut asks_at = (began + wait).min(gives_up);
        // What is said as the wait ends, and whether the node is
        // watched on after it.
        let (over, mut watches) = loop {
            let left = async {
                tokio::select! {
                    biased;
                    left = leaves(&node, &on, &target, session, waits, &mut keeps_seen) => Some(left),
                    () = tokio::time::sleep_until(asks_at) => None,
                }
            };
            let left = match came(heard_or(&mut pressed.key, windows, left).await, code) {
                Ok(left) => left,
                Err(ended) => return self.handed_back_or(ended, code),
            };
            match left {
                Some(Leaves::Left(said)) => {
                    self.say(&said);
                    return code;
                }
                Some(Leaves::Moved(moved, by)) => {
                    if self.follows(&moved, by) {
                        return hold::holder::PARKED;
                    }
                    if moved.words.is_some() {
                        // Why it is not followed was said.
                        break (None, false);
                    }
                }
                None => {
                    let now = tokio::time::Instant::now();
                    let asked = carried(&node, &saw.id, &on, None);
                    let asked = heard_or(&mut pressed.key, windows, asked).await;
                    let takes = match came(asked, code) {
                        Ok(takes) => takes,
                        Err(ended) => return self.handed_back_or(ended, code),
                    };
                    if matches!(takes, Carried::Nowhere) {
                        break (Some(carried_no_more(&saw.name, &on)), false);
                    }
                    if now >= gives_up {
                        break (Some(listed_nowhere(&saw.name)), true);
                    }
                    wait = (wait * 2).min(self.returns_within);
                    asks_at = (now + wait).min(gives_up);
                }
            }
        };
        if let Some(over) = over {
            self.say(&over);
        }
        self.say(ACTS[1]);
        loop {
            let left = async {
                if watches {
                    leaves(&node, &on, &target, session, waits, &mut keeps_seen).await
                } else {
                    std::future::pending().await
                }
            };
            let left = match came(heard_or(&mut pressed.key, windows, left).await, code) {
                Ok(left) => left,
                Err(ended) => return ended.unwrap_or(code),
            };
            match left {
                Leaves::Left(said) => {
                    self.say(&said);
                    return code;
                }
                Leaves::Moved(moved, by) => {
                    if self.follows(&moved, by) {
                        return hold::holder::PARKED;
                    }
                    // Why it is not followed was said where it was.
                    watches = moved.words.is_none();
                }
            }
        }
    }

    /// Follows the session, a window on this hold, to where this
    /// machine's node listed it at the ask made after the try
    /// before dropped ([`Windows::notes`]), answering what the join
    /// ends with where it does: as a parked program does, its
    /// holder starting the words that join the session there in
    /// this join's place ([`Self::follows`]). A machine turned down
    /// once its sessions were carried off drops every try at once,
    /// and the watch a try keeps stands only while its words run,
    /// so a window on such a machine tried it for good and never
    /// went where its session had (our council 000130 of 10
    /// December 2026; Joel, 9 December 2026: "as long as we move
    /// sessions before turning down cloud machines it shouldn't
    /// matter"). It follows at once where the node's carries,
    /// asked once a try, say one takes the session away and lead it
    /// to where it is listed ([`Carried::leads_to`]). The ask and
    /// what follows it come after this process's part of a join's
    /// first wait as it is unless a test gives one, a second
    /// ([`spread`]), so the windows of one machine turned
    /// down, whose tries dropped in one instant, ask and dial across
    /// a second and not in step (KP0L6A, 10 December 2026: a handful
    /// of one person's windows, who sits through the wait).
    /// With none on record it follows only once [`GONE_AT`] such
    /// asks in a row found no session running in the hold joined:
    /// a carry's record may be gone, or the node started again
    /// since, but one listing read amiss moves no window. A move
    /// that may not be followed is said why once ([`Self::may_follow`])
    /// and tried for no more until the node lists another.
    pub(super) async fn follows_from_a_drop(&mut self) -> Option<i32> {
        let windows = self.windows.as_mut()?;
        let Elsewhere { id, moved, by } = windows.elsewhere.take()?;
        if windows.refused.as_ref() == Some(&moved) {
            return None;
        }
        let gone = windows.gone;
        tokio::time::sleep(spread(Waits::default().first)).await;
        let recorded = carried(&self.node, &id, &self.on, Some(&moved.to))
            .await
            .leads_to(&moved.to, self.account);
        if !recorded && gone < GONE_AT {
            return None;
        }
        if self.follows(&moved, by) {
            return Some(hold::holder::PARKED);
        }
        if let Some(windows) = self.windows.as_mut() {
            windows.refused = Some(moved);
        }
        None
    }

    /// What a wait at a window that still waits on a carry, its
    /// join's words ended with `code`, ends the command with, the
    /// wait `ended` so ([`came`]): where the last window went the
    /// join is handed back to its holder ([`Self::hands_back`]),
    /// ending as a parked program does, or ends with `code` where
    /// it can't be.
    fn handed_back_or(&mut self, ended: Option<i32>, code: i32) -> i32 {
        match ended {
            Some(ended) => ended,
            None if self.hands_back() => hold::holder::PARKED,
            None => code,
        }
    }

    /// Whether this join, its last window gone, is handed back to its
    /// holder to be started again: its wake written, so that exiting
    /// as a parked program does starts its command again at once
    /// ([`hold::WAKE_SAID`]). Before it exits so it ends the words it
    /// ran and what they started ([`hung_up`]). Started again, it
    /// waits for a window. False where no wake is named or it can't
    /// be written: the join then stays, as it did before.
    pub(super) fn hands_back(&mut self) -> bool {
        let wake = std::env::var_os(hold::WAKE_SAID).filter(|wake| !wake.is_empty());
        let written = wake.is_some_and(|wake| std::fs::write(wake, b"{}\n").is_ok());
        if written {
            // Whatever the node says of the session, this window is gone.
            self.closes.push(hold::holder::PARKED);
        }
        written
    }
}
