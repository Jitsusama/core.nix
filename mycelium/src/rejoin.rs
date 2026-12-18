//! A session on another machine joined from a terminal here, and joined
//! again each time the way there drops: `mycelium attach --on MACHINE`,
//! the words a node serves for a session elsewhere, reached over SSH or
//! by a provider's program. One dropped link closed 17 windows on
//! 2026-11-16, each on a session still running on the other machine.
//!
//! Long because its tests, over three quarters of it, each walk a
//! window through its tries, what the node said of its session and the
//! keys pressed. How keys are read and where carries lead is held by
//! cases beside that code, in `rejoin/keys.rs` and `rejoin/carries.rs`.
//!
//! A join that ends otherwise ends its window with the code it ended
//! with, but for one that failed, with somebody at it, whose session
//! the node still lists running: that window stays, says which session
//! it was and how its join ended, joins again at Return and closes at
//! Ctrl+C or Ctrl+D, with the code Ctrl+C ends anything with, or by
//! itself once the node says the session ended, with the code its
//! join ended with. Two
//! windows on sessions in rooms closed themselves on 2026-12-09, the
//! sessions still running, and nothing was left to say which they had
//! been. A join that ended with 3, as one does whose pi host let the
//! conversation go back to plain pi ([`hold::holder::RELEASED`]), is
//! no such failure: its window closes at once with that code, a line
//! said first where somebody is at it, so what runs in the window
//! next reads that code.
//!
//! A join by the id of a hold its session stands in no more, as a
//! window keeps one from before that machine booted, is led on by
//! this machine's node ([`Joining::led`]): where one row alone
//! there says the session stood in that hold, the window says so
//! and joins the hold the row says it stands in now. The join on
//! the other machine runs as the account its way reaches, which
//! that machine's node may lead nowhere (seen on a room, 11
//! December 2026).
//!
//! A join that is its hold's own program, as the one a session carried
//! to another machine leaves running in its hold here, joins only
//! while a terminal is joined to that hold ([`Windows`]). The holder
//! there counts each join as a terminal, so a join with nobody at it
//! had a session no terminal ever joined read as joined, and as a
//! window lost once its hold here ended (9 December 2026).
//!
//! While a link is down the join keeps one line of it ([`Lost`]), on
//! two short rows so neither wraps: when the link was lost, and the
//! tries since, which count. Where a terminal shows it, what the window
//! showed is moved up whole and the line is kept alone at the window's
//! top, all beneath it cleared as each try begins, so what a try says,
//! SSH or a program that makes its connection, shows through the wait
//! after it and is gone at the next. With the network down some three
//! minutes, each try of each window had added a line of SSH's and a
//! line of the join's beneath the last, none saying when the link went
//! (Joel's home, 9 December 2026).
//!
//! Each try after a drop runs the words the node says join the session
//! now ([`reached_now`](listed::reached_now)): a window served its words once dialled by a
//! provider its node had left for as long as it stood (the same day).

mod carries;
mod driven;
mod hung;
mod keys;
mod listed;
mod lost;
mod over;
mod terminal;
mod told;
mod waited;
mod windows;

use std::io;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::Value;
use tokio::sync::oneshot;

use crate::hold;
use crate::link::dial::{KEPT_ALIVE, named};
use crate::record::{Session, State};
use hung::terminal_hung_up;
pub use keys::Key;
use keys::closes;
pub use listed::LEFT_AFTER;
pub use lost::Lost;
pub use over::{Over, Takes};
use terminal::{terminal_kept, terminal_put_back};
pub use told::{Told, tells};
pub use windows::Windows;

/// The code SSH ends with when it couldn't connect or its connection
/// dropped, rather than one the command there ended with.
pub const DROPPED: i32 = 255;

/// The code a join ends with when the person stops it with Ctrl+C while
/// it waits to join again: 128 and SIGINT's number, as a shell says it.
pub const INTERRUPTED: u8 = 130;

/// What a join ends with once its own terminal has hung up, while
/// it waits for a window, while the words it ran run, or before it
/// tries again: as a shell says of a process a hang-up ended.
const HUNG_UP: i32 = 129;

/// What puts a terminal back from the modes a program there set, which
/// SSH leaves set when its way drops, though it puts back the terminal's
/// own settings: the kitty keyboard flags popped first, so Ctrl+C is ^C
/// again, then the alternate screen left, the cursor shown, the wrap at
/// the last column turned on, colour and style put back and the plain
/// character set named the first and shifted in, and mouse and focus
/// reports and bracketed paste turned off. With wrap left off, as a
/// program that draws the whole screen leaves it, each character of a
/// line past the last column is written over that column, so a line
/// wider than the window loses its end unseen; and what is said after
/// a program that drew in colour or in the line-drawing set, cut off,
/// is said in them. None of these moves the cursor.
pub const RESET: &str = "\x1b[<u\x1b[?1049l\x1b[?25h\x1b[?7h\x1b[m\x1b(B\x0f\
                         \x1b[?1000l\x1b[?1002l\x1b[?1003l\x1b[?1006l\x1b[?1004l\x1b[?2004l";

/// How long this machine's node has to say whether a session still runs.
const ASKED_WITHIN: Duration = Duration::from_secs(5);

/// How many times running a join is led on ([`Joining::led`]) with
/// no try between that held. A row says the hold its session stands
/// in now, so one lead reaches it, and two more allow for a session
/// begun again between the node's answer and the try. Past them the
/// window ends as where no row leads: a node whose rows lead round
/// and round has a join ask no more of the other machine.
const LED_MOST: usize = 3;

/// The words that join, from a terminal here, the session that `joins`
/// joins on the machine `on`, given `there`, the words that run `joins`
/// there: a `mycelium attach --on` here, in the realm and naming the
/// session as `joins` does, carrying `there` whole after `--`, so it
/// joins again with no link of the node's, as the link may be what
/// dropped. Words that join nothing are `there` as they are.
#[must_use]
pub fn served(on: &str, joins: &[String], there: Vec<String>) -> Vec<String> {
    let Some(at) = joins.iter().position(|word| word == "attach") else {
        return there;
    };
    let (before, after) = joins.split_at(at + 1);
    before
        .iter()
        .cloned()
        .chain(["--on".to_owned(), on.to_owned()])
        .chain(after.iter().cloned())
        .chain(["--".to_owned()])
        .chain(there)
        .collect()
}

/// What bounds how long SSH has to reach a machine and open its
/// session with it, where the words that join give no bound of their
/// own, three times the bound a node's own asks over SSH carry, which
/// open no window. A try begun while
/// the way is down then ends as a dropped way does within seconds,
/// and the next follows it, where it waited as long as the system
/// lets a connection wait, minutes after the way was back (Joel's
/// home, 9 December 2026). A machine slower than this to answer is
/// tried again too, where it was waited for: so the bound is some ten
/// times what the slowest of twenty connects from that home took to
/// the end of SSH's key exchange through a tunnel's own program
/// (1.45 seconds), since many windows that lose one link start as
/// many tunnels at once, and a try cut short after the far SSH let
/// it in counts there against every later one from the same
/// address.
const CONNECTS_WITHIN: &str = "ConnectTimeout=15";

/// `words` that join over SSH, with [`KEPT_ALIVE`]'s options and
/// [`CONNECTS_WITHIN`] given after `ssh` where the words give none of
/// that name, so a way that dies unsaid ends within seconds and is
/// joined again, and a try into a way that is down ends too, even by
/// words a node served before it gave them itself. Words that run
/// anything but `ssh` are as they are.
#[must_use]
pub fn kept_alive(words: Vec<String>) -> Vec<String> {
    let [interval, count] = KEPT_ALIVE;
    over_ssh_with(words, &[interval, count, CONNECTS_WITHIN])
}

/// `words` that run `ssh`, with each of `options` they give none of
/// that name given after `ssh`, ahead of all they say. Words that run
/// anything but `ssh` are as they are.
fn over_ssh_with(mut words: Vec<String>, options: &[&str]) -> Vec<String> {
    let ssh = words.first().is_some_and(|program| {
        Path::new(program)
            .file_name()
            .is_some_and(|name| name == "ssh")
    });
    if !ssh {
        return words;
    }
    // SSH reads options up to its destination; `--` before it ends them.
    let ends = words
        .iter()
        .skip(1)
        .position(|word| word == "--")
        .map_or(words.len(), |at| at + 1);
    let given: Vec<String> = words[1..ends]
        .iter()
        .map(|word| named(word.strip_prefix("-o").unwrap_or(word)))
        .collect();
    let adding: Vec<String> = options
        .iter()
        .filter(|option| !given.contains(&named(option)))
        .flat_map(|option| ["-o".to_owned(), (*option).to_owned()])
        .collect();
    words.splice(1..1, adding);
    words
}

/// How long a join waits before each try again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Waits {
    /// The first wait, and the wait again after a try that held.
    pub first: Duration,
    /// The longest, however many tries in a row dropped.
    pub most: Duration,
    /// How long a try must have run to count as joined, so the drop that
    /// ends it waits only `first` again: longer than a try that died
    /// connecting at each of two addresses, [`CONNECTS_WITHIN`] at
    /// each, which joined nothing. And how long a node must keep a
    /// join's word of its window for it to be told again after
    /// `first` ([`tells`]).
    pub held: Duration,
    /// How long the node has to say a session ended whose join ended
    /// otherwise than as a dropped way does, before its window stays: a
    /// session's end reaches the node here after its join has ended.
    /// And how long a window that stays waits before each time it asks
    /// the node again, since a home node holds a worker's word of an end
    /// for longer than this before carrying it out.
    pub settles: Duration,
}

impl Default for Waits {
    fn default() -> Self {
        Self {
            first: Duration::from_secs(1),
            most: Duration::from_secs(30),
            held: Duration::from_secs(45),
            settles: Duration::from_secs(2),
        }
    }
}

/// Whether a session joined still runs, as this machine's node knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Still {
    /// It runs, or its machine is out of reach, so it may; said by its
    /// title or else its id.
    Runs(String),
    /// It has ended, said by its title or else its id.
    Ended(String),
    /// The node doesn't say: it lists no such session, or didn't answer.
    Unknown,
}

/// Which session a join joins, as the node lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// One a holder keeps, by its held id.
    Held(String),
    /// A conversation within a pi host, by the host's key and the
    /// conversation's id.
    Hosted {
        /// The host's key.
        host: String,
        /// The conversation's id.
        conversation: String,
    },
}

impl Target {
    fn is(&self, session: &Session) -> bool {
        match self {
            Self::Held(id) => session.held.as_deref() == Some(id),
            Self::Hosted { host, conversation } => {
                session.host.as_deref() == Some(host)
                    && session.conversation.as_deref() == Some(conversation)
            }
        }
    }

    fn id(&self) -> &str {
        match self {
            Self::Held(id) => id,
            Self::Hosted { conversation, .. } => conversation,
        }
    }
}

/// Whether the session `target` names on `on` still runs, as `sessions`,
/// the node's, say: ended only when they list it ended and not parked for
/// its holder to start again as it is joined. One they don't list is
/// unknown, since a link may not have carried it yet, and joining one
/// gone indeed fails there with a code of its own, ending the join.
#[must_use]
pub fn still(sessions: &[Session], on: &str, target: &Target) -> Still {
    let Some(session) = sessions
        .iter()
        .find(|session| session.machine == on && target.is(session))
    else {
        return Still::Unknown;
    };
    let title = session
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty());
    let name = title.unwrap_or(target.id()).to_owned();
    let parked = session.presence.get("state").and_then(Value::as_str) == Some("parked");
    if session.state != State::Ended || parked {
        return Still::Runs(name);
    }
    Still::Ended(name)
}

/// Where a join of a hold that holds its session no more is led on:
/// the hold this machine's node says the session stands in now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Led {
    /// The hold the join named, which its session stood in before.
    pub was: String,
    /// The hold the node says it stands in now, joined in its place.
    pub now: String,
    /// The session, by its title or else the id of that hold.
    pub name: String,
}

/// What hears the keys of a window that stays ([`Joining::hears`]).
pub struct Hearing {
    /// The person's next key that says anything, once it is typed.
    pub key: oneshot::Receiver<Key>,
    /// What, let go, has the terminal read for that key no more;
    /// none where nothing reads one.
    pub leaves: Option<std::os::unix::net::UnixStream>,
}

impl Hearing {
    /// Has the terminal read for a key no more, and answers the key
    /// heard before that, where one was. Once it answers, nothing of
    /// this reads the terminal: what is typed from then is the next
    /// join's, whole.
    pub async fn left(mut self) -> Option<Key> {
        let Some(leaves) = self.leaves.take() else {
            return self.key.try_recv().ok();
        };
        drop(leaves);
        self.key.await.ok()
    }
}

/// A session joined over a way that drops.
pub trait Joining {
    /// Runs the words that join it once, answering the code they ended
    /// with.
    fn join(&mut self) -> impl Future<Output = io::Result<i32>>;

    /// Whether it still runs there, as this machine's node knows it.
    fn still(&mut self) -> impl Future<Output = Still>;

    /// Where this machine's node leads the join on from the hold it
    /// names, which no session it lists stands in: the hold of the
    /// one session it says stood in that hold before, which the next
    /// try joins in its place. None where it leads nowhere.
    fn led(&mut self) -> impl Future<Output = Option<Led>>;

    /// Puts the person's terminal back as it was before the join there
    /// set its modes, which a dropped way leaves set.
    fn reset(&mut self);

    /// Says `line` to the person.
    fn say(&mut self, line: &str);

    /// The time of day, by this machine's clock, as [`Lost`] says it.
    fn now(&self) -> String;

    /// Says the line of `lost` to the person as a try for the link
    /// again begins: where a terminal shows it, alone at the top of
    /// the window, all the try before it said cleared from beneath it,
    /// so one line stays and counts; and elsewhere as a line of its
    /// own.
    fn counts(&mut self, lost: &mut Lost);

    /// Whether somebody is there to ask what to do once a try has
    /// ended with `code`, which no dropped way ends with.
    fn stays(&self, code: i32) -> bool;

    /// Drops what was typed at the try that ended, which was meant for
    /// the program joined, and answers what hears the person's next
    /// key that says anything ([`Key`]): Ctrl+C or Ctrl+D where the
    /// terminal hands it over as a key, the end of what is typed, that the
    /// terminal has gone, as an answer that never comes is read too,
    /// or Return, which joins again, but only once `returns` says
    /// the person was asked: a Return typed before answers nothing.
    /// A terminal the try left read by the character is left
    /// answering each key as it comes, whatever least count it had.
    /// It borrows nothing, so the node is asked on while it waits,
    /// and the terminal is read for that key until what this
    /// answers is let go ([`Hearing`]).
    fn hears(&mut self, returns: Arc<AtomicBool>) -> Hearing;

    /// Says `line` to the person, dropping first what was typed and
    /// not yet heard, which answers nothing asked since.
    fn asks(&mut self, line: &str);
}

/// `title` between quotes, each quote and backslash of its own behind
/// a backslash: it is the session's own word, so none of it may read
/// as this window's.
fn quoted(title: &str) -> String {
    let mut quoted = String::from('"');
    for letter in title.chars() {
        if matches!(letter, '"' | '\\') {
            quoted.push('\\');
        }
        quoted.push(letter);
    }
    quoted.push('"');
    quoted
}

/// What a window says as it stays on the session `title` on `on`
/// whose join ended with `code`, before it says what the person may
/// do ([`ACTS`]). It says listed and not running: a session whose
/// machine is out of reach, or parked for its holder to start again,
/// is listed too.
fn staying(title: &str, on: &str, code: i32) -> String {
    format!(
        "{} is still listed on {on}, and its join ended with {code}.",
        quoted(title)
    )
}

/// What a window says as it closes on a join on `on` that ended as
/// one does whose pi host let the conversation go back to plain pi
/// ([`hold::holder::RELEASED`]). What happened is said first, for
/// the person who reads it, and the code last: nothing but the code
/// says the host did, so the line says whose word it is (the lead's
/// word of 11 December 2026).
fn released(on: &str) -> String {
    format!(
        "The pi host on {on} let the conversation go back to plain pi, so this window isn't \
         kept to join it again: its join ended with {}, which is how the host says so.",
        hold::holder::RELEASED
    )
}

/// What a window says as it is led on, on `on`, from the hold it
/// named to the hold its session stands in now ([`Joining::led`]):
/// both ids, so its person knows which hold the window is on from
/// then, and whose word it is. The session's name is its own word,
/// said between quotes ([`quoted`]).
fn led_on_line(on: &str, led: &Led) -> String {
    let Led { was, now, name } = led;
    format!(
        "Joining {now} on {on} in place of {was}: {} stood in {was} before, and this machine's \
         node says it is held as {now} now.",
        quoted(name)
    )
}

/// What a person may do at a window that stays, said a line each
/// after the line that names its session and none wider than 40
/// columns: a title and a machine's name run as long as they like,
/// and what the keys do must read whole in a window however narrow.
const ACTS: [&str; 2] = [
    "Return joins it again.",
    "Ctrl+C or Ctrl+D closes this window.",
];

/// Says to the person at `joining` what they may do there.
fn acts(joining: &mut impl Joining) {
    for act in ACTS {
        joining.say(act);
    }
}

/// The name of the session `joining` joins, where the node still lists
/// it running once `settles` has passed, asked five times over that
/// long; none as soon as the node says it ended or doesn't say.
async fn outlives(joining: &mut impl Joining, settles: Duration) -> Option<String> {
    let asked = tokio::time::Instant::now();
    loop {
        let Still::Runs(name) = joining.still().await else {
            return None;
        };
        if asked.elapsed() >= settles {
            return Some(name);
        }
        tokio::time::sleep(settles / 4).await;
    }
}

/// What a try over `joining` that ended with `code`, no dropped way's,
/// ends the command with, or none where it is to be joined again. It
/// ends it at once where the try ended well, as a join does when its
/// session's program ends, where Ctrl+C ended it, where it ended as
/// a join does whose pi host let the conversation go back to plain
/// pi ([`hold::holder::RELEASED`]), and where nobody
/// [stays](Joining::stays); and otherwise if the node says the session
/// ended, or doesn't say, within `waits.settles`, unless the node
/// then leads the join on from a hold its session stands in no more
/// ([`Joining::led`]): it puts the terminal back, says where it is
/// led, one line ([`led_on_line`]), and is to be joined again at
/// once, no key asked for. It is asked where it leads while `leads`,
/// the leads followed since a try last held, are fewer than
/// [`LED_MOST`], and a key or Ctrl+C is heard before its answer;
/// the terminal is read for a key no more before the line is said
/// ([`Hearing::left`]), and a key heard until then closes the window
/// still, so the join that follows is typed at whole.
/// A join that ended
/// as a release does keeps no window whatever the node lists, as a
/// join of a host on this machine keeps none: what runs in the
/// window next reads a release by that code alone, and a window that
/// stayed kept the code from it until a key (the lead's ruling of 11
/// December 2026). Where somebody stays it puts the terminal back,
/// drops what was typed and not yet read, which was meant for the
/// program joined and would else be read by what runs in the window
/// next, and says so, one line ([`released`]); the node is not
/// asked whether the session runs. A join that is its hold's own
/// has asked of a carry of its session before any of this, as after
/// every try that ended so, and where one takes the session has
/// waited for it. Any words that end so for
/// another reason close a window that Return would have joined
/// again. A session still
/// listed running then keeps the window, which puts the terminal back,
/// says so and the code, then what Return does there and that Ctrl+C
/// or Ctrl+D closes it, a line each ([`ACTS`]), and joins again at
/// Return. Ctrl+C there ends
/// it with [`INTERRUPTED`] whatever the try ended with, handed over
/// as a signal or as a key: closing the window is the person's own
/// choice, and what started the window must not read it as the
/// join's failure. Ctrl+D there, the end of what is typed on a
/// terminal read by the line and a key on one read by the
/// character, is the person's own close too and ends it the
/// same. A terminal that has gone ends it with the code,
/// where the hang-up signal it sends as it goes has not ended the
/// command first. A key is heard from
/// the moment the try has ended, so Ctrl+C or Ctrl+D closes the window while
/// it still finds out whether the session runs, though a Return
/// typed then joins nothing; it is heard while the node is asked
/// as between asks, before the node's answer where both come
/// together, and an ask still unanswered then is left behind and
/// not waited out. While it stays it
/// asks the node again every `waits.settles`, and ends with the code,
/// saying so, once the node says the session ended: a home node holds
/// a room's word of an end before carrying it out, so a session that
/// truly ended is still listed as the window comes to stay. A node
/// that no longer says closes nothing: one started again lists no
/// session of another machine until its link carries it. But the
/// window says so, once, and says the session listed again if it is:
/// a node lists another machine's session until it carries out its
/// end and then no more, never as ended, so a session listed no
/// longer has most likely ended.
async fn ends_with(
    on: &str,
    joining: &mut impl Joining,
    waits: Waits,
    code: i32,
    interrupted: &mut (impl Future<Output = ()> + Unpin),
    leads: &mut usize,
) -> Option<u8> {
    let ended = u8::try_from(code).unwrap_or(1);
    if code == i32::from(hold::holder::RELEASED) && joining.stays(code) {
        joining.reset();
        joining.asks(&released(on));
        return Some(ended);
    }
    if code == 0 || code == i32::from(INTERRUPTED) || !joining.stays(code) {
        return Some(ended);
    }
    // Heard from here, before the window says whether it stays: a
    // person who closes it while it finds out has closed it.
    let returns = Arc::new(AtomicBool::new(false));
    let mut pressed = joining.hears(Arc::clone(&returns));
    let runs = tokio::select! {
        biased;
        key = &mut pressed.key => return closes(key.unwrap_or(Key::Gone), ended),
        () = &mut *interrupted => return Some(INTERRUPTED),
        name = outlives(&mut *joining, waits.settles) => name,
    };
    let Some(mut name) = runs else {
        if *leads >= LED_MOST {
            return Some(ended);
        }
        let led = tokio::select! {
            biased;
            key = &mut pressed.key => return closes(key.unwrap_or(Key::Gone), ended),
            () = &mut *interrupted => return Some(INTERRUPTED),
            led = joining.led() => led,
        };
        let Some(led) = led else {
            return Some(ended);
        };
        let heard = tokio::select! {
            biased;
            () = &mut *interrupted => return Some(INTERRUPTED),
            heard = pressed.left() => heard,
        };
        if let Some(key) = heard {
            return closes(key, ended);
        }
        *leads += 1;
        joining.reset();
        joining.say(&led_on_line(on, &led));
        return None;
    };
    joining.reset();
    joining.asks(&staying(&name, on, code));
    returns.store(true, Ordering::Release);
    acts(&mut *joining);
    // Whether the last line said is that the node lists it.
    let mut listed = true;
    loop {
        // A key is heard before all else that came with it: what the
        // person chose is not lost to the node's word of the session.
        tokio::select! {
            biased;
            key = &mut pressed.key => return closes(key.unwrap_or(Key::Gone), ended),
            () = &mut *interrupted => return Some(INTERRUPTED),
            () = tokio::time::sleep(waits.settles) => {}
        }
        let still = tokio::select! {
            biased;
            key = &mut pressed.key => return closes(key.unwrap_or(Key::Gone), ended),
            () = &mut *interrupted => return Some(INTERRUPTED),
            still = joining.still() => still,
        };
        match still {
            Still::Ended(name) => {
                joining.say(&format!("{name} has ended."));
                return Some(ended);
            }
            Still::Unknown if listed => {
                listed = false;
                joining.say(&format!(
                    "This machine's node no longer says whether {} runs on {on}; it may have \
                     ended.",
                    quoted(&name)
                ));
                acts(&mut *joining);
            }
            Still::Runs(runs) if !listed => {
                listed = true;
                name = runs;
                joining.say(&staying(&name, on, code));
                acts(&mut *joining);
            }
            Still::Unknown | Still::Runs(_) => {}
        }
    }
}

/// Joins over `joining` until a try ends otherwise than as a dropped way
/// does, answering the code it ended with, unless its window stays to
/// be joined again ([`ends_with`]). After each drop it asks whether the
/// session still runs and
/// puts the terminal back, answering 0 once it has ended, and
/// otherwise tries again after a wait:
/// `waits.first`, doubling with each drop in a row up to `waits.most`,
/// and `first` again after a try that held, whose drop is a link lost
/// anew. As each try begins, and not before, it says when the link to
/// `on` was lost and which try this is ([`Lost`]): what the try
/// before said, why it failed among it, stands through the wait
/// where its person can read it, and is cleared only then. One line
/// is said a try, so no faster than the least wait.
/// Ctrl+C, as `interrupted` resolves, ends it with [`INTERRUPTED`].
/// By whichever of those ends it comes to, a terminal that reads
/// other than it did as the command began, set by the join to hand
/// keys over as typed or left so by a program that put nothing
/// back, is put back as it was then ([`terminal_put_back`]), its
/// modes read here before the first try; a join that is killed
/// puts nothing back.
pub async fn rejoin(
    on: &str,
    joining: &mut impl Joining,
    waits: Waits,
    interrupted: impl Future<Output = ()>,
) -> io::Result<u8> {
    terminal_kept();
    let ended = tries(on, joining, waits, interrupted).await;
    terminal_put_back();
    ended
}

/// What [`rejoin`] ends with, before the terminal is put back.
async fn tries(
    on: &str,
    joining: &mut impl Joining,
    waits: Waits,
    interrupted: impl Future<Output = ()>,
) -> io::Result<u8> {
    let mut interrupted = std::pin::pin!(interrupted);
    let mut wait = waits.first;
    let mut lost: Option<Lost> = None;
    // The leads followed since a try last held ([`LED_MOST`]).
    let mut leads = 0;
    loop {
        let began = tokio::time::Instant::now();
        let code = tokio::select! {
            code = joining.join() => code?,
            () = &mut interrupted => return Ok(INTERRUPTED),
        };
        // A try that held joined its hold: the leads before it
        // count no more.
        if began.elapsed() >= waits.held {
            leads = 0;
        }
        if code != DROPPED {
            let ends =
                ends_with(on, &mut *joining, waits, code, &mut interrupted, &mut leads).await;
            if let Some(ended) = ends {
                return Ok(ended);
            }
            wait = waits.first;
            lost = None;
            continue;
        }
        if began.elapsed() >= waits.held {
            wait = waits.first;
            lost = None;
        }
        let at = joining.now();
        let still = joining.still().await;
        joining.reset();
        if let Still::Ended(name) = still {
            joining.say(&format!("{name} has ended."));
            return Ok(0);
        }
        let lost = lost.get_or_insert_with(|| Lost {
            on: on.to_owned(),
            at,
            tries: 0,
            was: 0,
        });
        tokio::select! {
            () = tokio::time::sleep(wait) => {}
            () = &mut interrupted => return Ok(INTERRUPTED),
            // Nobody reads a terminal that has hung up, so it is
            // tried for no more.
            () = terminal_hung_up() => return Ok(u8::try_from(HUNG_UP).unwrap_or(1)),
        }
        lost.tries += 1;
        joining.counts(lost);
        wait = (wait * 2).min(waits.most);
    }
}

#[cfg(test)]
mod tests;
