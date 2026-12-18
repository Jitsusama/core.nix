//! How a node asks for its own machine to be stopped once its
//! keeper releases it: where root armed it for that and the word of
//! its keeper lies on the machine, it lays the request a look would
//! ([`stops_itself`]) once nothing is on the machine for
//! [`QUIET`] together, and powers nothing off itself.
//!
//! A machine that takes runs alone is listed by a keeper, which
//! judges by its own need when the machine may go; the realm's pack
//! weighs every machine that costs money by another need, and says
//! one fewer of none while it is short. So such a machine's end is
//! keyed on its keeper's word and on nothing a look reads: this
//! runs beside the looks, each [`READ_EVERY`], whether or not the
//! node looks at all, and a machine no keeper lists still ends by
//! its look alone.
//!
//! Root says where the word lies, by one line of the file that arms
//! a node to ask for its own machine's stop
//! ([`stops_itself::ARMS_AT`]): [`RELEASED`], a space and a path
//! from the root, beside the lines that name machines. Only a file
//! that names the node's own machine and that place arms it for
//! this; a node from before that line takes a file holding it as
//! not taken, and asks for nothing. A file that names no place has
//! the node read nothing more than that file, and weigh nothing.
//!
//! A machine that takes runs is kept off the sessions' list by a
//! taint that refuses for good, which a look weighs as keeping it
//! up; its keeper's release would then end in a hand's stop each
//! time. So root's file may name such taints too, a line a key:
//! [`TOLERATES`], a space and the key. A taint the machine declares
//! under a key the file tolerates doesn't keep it up once its keeper
//! released it ([`kept`]); every other that refuses work for good
//! does, and a look weighs each as it did. A file that tolerates a
//! taint and names no place isn't taken.
//!
//! The word is its keeper's to write and root's to judge: a plain
//! file, opened past no link, of [`WORD_HOLDS`] bytes at the most,
//! whose first line reads [`RELEASED`] and the machine's own name,
//! so a word copied with an image releases no other machine. The
//! node reads nothing more of it and holds it to no owner, since
//! its keeper is not root: whoever may write there can have the
//! node ask, and no more than ask. Who laid the word, how old it is
//! and whether its keeper lists the machine again are root's to
//! judge as it reads the request: no reader of it is in this
//! crate.
//!
//! The count is the node's own and in memory alone. It runs while
//! the word lies as it did and nothing keeps the machine up, by the
//! weighing a look's asking uses but for the taints the file
//! tolerates ([`kept`]); anything on the machine, a word gone or one
//! that reads otherwise begins it again, and so do other taints
//! tolerated and a node that starts again. At [`QUIET`] the
//! node keeps a line of the asking in the folder its request lies
//! in, a day's file as the looks keep, and then lays the request,
//! which says its keeper released it. It asks again no sooner than
//! a stop of another machine would be asked again.

use std::fs;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use jiff::Timestamp;
use rustix::fs::{Mode, OFlags};
use tokio::time::Instant;

use super::super::{Shared, rests};
use super::acts::Acting;
use super::armed::text_of;
use super::stops_itself::{self, ASKS_IN, Ended};
use crate::facts;
use crate::store::Store;

/// The word a line of root's file names the place of a keeper's
/// word with, and a keeper's word reads before the machine's name.
pub(super) const RELEASED: &str = "released";

/// The word a line of root's file names a taint with that keeps a
/// machine up no more once its keeper released it.
pub(super) const TOLERATES: &str = "tolerates";

/// How often a node reads root's file, and its keeper's word where
/// that file names a place for one: half a minute.
pub(super) const READ_EVERY: Duration = Duration::from_secs(30);

/// For how long nothing is on a machine its keeper released before
/// its node asks for its stop: five minutes together.
pub(super) const QUIET: Duration = Duration::from_secs(300);

/// The most bytes a keeper's word holds and is taken.
pub(super) const WORD_HOLDS: u64 = 4096;

/// Why the node asks, as its request says it for root's log.
const WHY: &str = "its keeper released it and nothing is on it";

/// The place `line` of root's file names for a keeper's word, none
/// where it is no such line: [`RELEASED`], a space and a path from
/// the root.
pub(super) fn place_named(line: &str) -> Option<&str> {
    let place = line.strip_prefix(RELEASED)?.strip_prefix(' ')?;
    place.starts_with('/').then_some(place)
}

/// The key of the taint `line` of root's file tolerates, none where
/// it is no such line: [`TOLERATES`], a space and a key, which is
/// whatever follows that holds no space and nothing unprinted.
pub(super) fn tolerated(line: &str) -> Option<&str> {
    let key = line.strip_prefix(TOLERATES)?.strip_prefix(' ')?;
    let printed = |letter: char| !letter.is_whitespace() && !letter.is_control();
    (!key.is_empty() && key.chars().all(printed)).then_some(key)
}

/// Where root's file says a keeper's word lies, and the keys of the
/// taints it tolerates, in their order.
type Armed = (PathBuf, Vec<String>);

/// Where the file at `file` says the word of `own`'s keeper lies and
/// which taints it tolerates, taken only where the user `owner` owns
/// it and its folder: none where there is no file, or one that names
/// no place or not this machine; or why the file isn't taken.
fn armed_as(file: &Path, owner: u32, own: &str) -> Result<Option<Armed>, String> {
    let Some(text) = text_of(file, owner)? else {
        return Ok(None);
    };
    let said = stops_itself::named(&text)?;
    let place = said.place.filter(|_| said.names.contains(own));
    let tolerates = said.tolerates.iter().map(|&key| key.to_owned());
    Ok(place.map(|place| (PathBuf::from(place), tolerates.collect())))
}

/// Where the file at `file` says the word of `own`'s keeper lies
/// ([`armed_as`]), whatever it tolerates.
#[cfg(test)]
pub(super) fn place_as(file: &Path, owner: u32, own: &str) -> Result<Option<PathBuf>, String> {
    Ok(armed_as(file, owner, own)?.map(|(place, _)| place))
}

/// What lies where a keeper's word goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Word {
    /// No file: its keeper hasn't released the machine.
    None,
    /// A file that isn't taken as its keeper's word, and why.
    Untaken(String),
    /// Its keeper's word, whole as it lies.
    Lies(String),
}

/// What lies at `place` for the machine `own`: its keeper's word
/// only where it is a plain file, opened past no link, of
/// [`WORD_HOLDS`] bytes at the most, whose first line reads
/// [`RELEASED`] and `own`.
pub(super) fn word_at(place: &Path, own: &str) -> Word {
    match word_of(place, own) {
        Ok(Some(word)) => Word::Lies(word),
        Ok(None) => Word::None,
        Err(why) => Word::Untaken(why),
    }
}

/// The text of the word at `place`, none where no file lies there,
/// or why what lies there isn't taken.
fn word_of(place: &Path, own: &str) -> Result<Option<String>, String> {
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let opened = match rustix::fs::open(place, flags, Mode::empty()) {
        Ok(opened) => fs::File::from(opened),
        Err(rustix::io::Errno::NOENT) => return Ok(None),
        Err(rustix::io::Errno::LOOP) => return Err("a link stands where it goes".to_owned()),
        Err(error) => return Err(io::Error::from(error).to_string()),
    };
    let about = opened.metadata().map_err(|error| error.to_string())?;
    if !about.is_file() {
        return Err("it isn't a plain file".to_owned());
    }
    let mut word = String::new();
    (opened.take(WORD_HOLDS.saturating_add(1)))
        .read_to_string(&mut word)
        .map_err(|error| error.to_string())?;
    if word.len() as u64 > WORD_HOLDS {
        return Err(format!("it holds more than {WORD_HOLDS} bytes"));
    }
    if word.split('\n').next() != Some(format!("{RELEASED} {own}").as_str()) {
        return Err(format!(
            "its first line doesn't read {RELEASED} and this machine's name"
        ));
    }
    Ok(Some(word))
}

/// What one reading takes in: where root's file says the word lies,
/// and what lies there, read only where the file names a place.
pub(super) type Read = (Result<Option<PathBuf>, String>, Option<Word>);

/// One reading for the machine `own` by the file at `file`, taken
/// as `owner`'s ([`read_tolerating`]), whatever it tolerates.
#[cfg(test)]
pub(super) fn read_as(
    root: (&Path, u32),
    own: &str,
    word: impl FnOnce(&Path, &str) -> Word,
) -> Read {
    read_tolerating(root, own, word).0
}

/// One reading for the machine `own` by the file at `file`, taken
/// as `owner`'s, and the keys of the taints that file tolerates,
/// none where it arms the node for no word. The word is read by
/// `word` only where that file names a place: a file that names
/// none has nothing more read.
pub(super) fn read_tolerating(
    (file, owner): (&Path, u32),
    own: &str,
    word: impl FnOnce(&Path, &str) -> Word,
) -> (Read, Vec<String>) {
    let (place, tolerates) = match armed_as(file, owner, own) {
        Ok(Some((place, tolerates))) => (Ok(Some(place)), tolerates),
        Ok(None) => (Ok(None), Vec::new()),
        Err(why) => (Err(why), Vec::new()),
    };
    let lies = (place.as_ref().ok())
        .and_then(Option::as_deref)
        .map(|place| word(place, own));
    ((place, lies), tolerates)
}

/// What keeps up a machine its keeper released, as of `now`, none
/// where nothing is there: as a look's asking weighs it
/// ([`stops_itself::kept`]), but for the taints `own` declares under
/// a key of `tolerates`, those root's file tolerates, which keep it
/// up no more. Every other taint that refuses work for good keeps
/// it up, one a condition sets under such a key among them.
pub(super) fn kept(
    seen: rests::Seen,
    own: &facts::Machine,
    tolerates: &[String],
    now: Timestamp,
) -> Vec<String> {
    let mut own = own.clone();
    if let Some(declared) = own.declared.as_mut() {
        (declared.taints).retain(|taint| !tolerates.contains(&taint.key));
    }
    stops_itself::kept(seen, &own, now)
}

/// What the armed line of the log ends on of the taints root's file
/// tolerates, by their keys: nothing where it tolerates none.
fn tolerated_said(keys: &[String]) -> String {
    let list = match keys {
        [] => return String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} or {last}", first.join(", ")),
    };
    format!("; a taint under {list} doesn't keep it up")
}

/// What a node keeps of asking for its machine's stop by its
/// keeper's word, in memory alone: what its log was last told of
/// root's file and of the word, so it is told once as each changes,
/// which taints that file tolerates, since when nothing has been on
/// the machine, and when it last asked.
#[derive(Debug, Default)]
pub(super) struct Count {
    /// What its log was told of root's file: the place it names and
    /// the taints it tolerates, or why it isn't taken; nothing while
    /// it named no place.
    armed: Option<Result<Armed, String>>,
    /// The keys of the taints root's file tolerates, as last read.
    tolerates: Vec<String>,
    /// What its log was told of the word: its text, or why it isn't
    /// taken; nothing while none lay.
    word: Option<Result<String, String>>,
    /// Since when nothing has been on the machine with the word
    /// lying as it does.
    since: Option<Instant>,
    /// What kept the machine up at the last reading, as its log
    /// was told.
    keeps: Vec<String>,
    /// The asking under way, and when its last ended.
    pub(super) judged: Acting,
}

impl Count {
    /// Takes the keys of the taints root's file tolerates as a
    /// reading found them, before that reading is taken in
    /// ([`Self::takes`]): the log is told of them with the place,
    /// and anew as they change, the count beginning again.
    pub(super) fn tolerating(&mut self, keys: Vec<String>) {
        self.tolerates = keys;
    }

    /// Takes in a reading made at `now`, answering whether the node
    /// is to ask and what its log is told. What keeps the machine
    /// up is weighed, by `keeps`, only where its keeper's word lies.
    pub(super) fn takes(
        &mut self,
        (place, word): Read,
        keeps: impl FnOnce() -> Vec<String>,
        now: Instant,
    ) -> (bool, Vec<String>) {
        let mut said = Vec::new();
        said.extend(self.armed_by(place));
        let Some(Ok((place, _))) = self.armed.clone() else {
            return (false, said);
        };
        let place = place.display();
        let read = match word.unwrap_or(Word::None) {
            Word::None => None,
            Word::Untaken(why) => Some(Err(why)),
            Word::Lies(word) => Some(Ok(word)),
        };
        if read != self.word {
            match (&read, &self.word) {
                (Some(Ok(_)), _) => said.push(format!(
                    "its keeper released this machine, by the word at {place}"
                )),
                (Some(Err(why)), _) => {
                    said.push(format!("takes no released word at {place}: {why}"));
                }
                (None, Some(Ok(_))) => {
                    said.push(format!("its keeper's released word at {place} is gone"));
                }
                (None, _) => {}
            }
            self.word = read;
            self.since = None;
            self.keeps.clear();
        }
        if !matches!(self.word, Some(Ok(_))) {
            return (false, said);
        }
        let keeps = keeps();
        if !keeps.is_empty() {
            self.since = None;
            if keeps != self.keeps {
                said.push(format!(
                    "left its own machine up, which its keeper released; what keeps it up: {}",
                    keeps.join(", ")
                ));
                self.keeps = keeps;
            }
            return (false, said);
        }
        self.keeps.clear();
        let since = *self.since.get_or_insert(now);
        (now.saturating_duration_since(since) >= QUIET, said)
    }

    /// Takes what root's file says of a place for the word, with
    /// the taints it tolerates ([`Self::tolerating`]), and answers
    /// what the log is told where either differs from the reading
    /// before: the count and what was told of the word begin again
    /// with it.
    fn armed_by(&mut self, place: Result<Option<PathBuf>, String>) -> Option<String> {
        let at = stops_itself::ARMS_AT;
        let tolerating = |place| (place, self.tolerates.clone());
        let now = (place.transpose()).map(|place| place.map(tolerating));
        if now == self.armed {
            return None;
        }
        let said = match &now {
            Some(Ok((place, tolerates))) => format!(
                "asks for its own machine to be stopped once its keeper releases it: root \
                 armed it, by the file at {at}, to ask so where its keeper's released word \
                 lies at {} and nothing is on it for {} s together{}",
                place.display(),
                QUIET.as_secs(),
                tolerated_said(tolerates)
            ),
            Some(Err(why)) => format!(
                "asks for its own machine to be stopped at no word of its keeper's, since \
                 the file at {at} isn't taken: {why}"
            ),
            None => format!(
                "asks no more for its own machine to be stopped once its keeper releases \
                 it: the file at {at} doesn't arm it for that"
            ),
        };
        self.armed = now;
        self.word = None;
        self.since = None;
        self.keeps.clear();
        Some(said)
    }
}

/// What the node's log is told of an asking by its keeper's word,
/// as it `ended`.
fn said_of(ended: &Ended) -> String {
    match ended {
        Ended::Unlaid(why) => format!(
            "left its own machine up, which its keeper released, since its request to be \
             stopped couldn't be laid: {why}"
        ),
        _ => format!(
            "asked for its own machine to be stopped: its keeper released it, nothing was \
             on it for {} s together, and its request is laid for root to read; the node \
             powers nothing off",
            QUIET.as_secs()
        ),
    }
}

/// Asks for `machine`'s stop at `at` by its keeper's word: keeps
/// the asking's line in the folder of its requests in `state`, the
/// node's state folder, a day's file there, and lays the request
/// only once that line is kept. One that can't be laid is a line
/// of its own, where one can be kept: nothing is kept where that
/// folder can't be taken as the node's own, as through a link.
pub(super) fn done(state: &Path, at: &str, machine: &str) -> Ended {
    let within = match stops_itself::asks_in(state) {
        Ok(within) => within,
        Err(error) => return Ended::Unlaid(error.to_string()),
    };
    let folder = state.join(ASKS_IN);
    let keep = |ended: &Ended| stops_itself::keeps(&folder, (at, machine), ended, true);
    let laid = keep(&Ended::Asked)
        .map_err(|why| format!("the line that says it asks isn't kept: {why}"))
        .and_then(|()| {
            stops_itself::request_in(&within, (machine, at), WHY).map_err(|error| error.to_string())
        });
    match laid {
        Ok(()) => Ended::Asked,
        Err(why) => {
            let ended = Ended::Unlaid(why);
            // The log is told of it whether or not a line is kept.
            drop(keep(&ended));
            ended
        }
    }
}

impl<S: Store> Shared<S> {
    /// Looks at what it would stop or start while `looks`, the
    /// folder of its looks, holds the word
    /// ([`Self::looks_to_stop_and_start`]), and beside that, whether
    /// or not it looks, asks for its own machine's stop once its
    /// keeper releases it ([`Self::asks_once_released`]).
    pub(in crate::node) async fn looks_and_asks(self, looks: PathBuf) {
        let state = looks.parent().map(Path::to_owned);
        let asks = self.clone();
        let asks = async move {
            if let Some(state) = state {
                asks.asks_once_released(state).await;
            }
        };
        tokio::join!(self.looks_to_stop_and_start(looks), asks);
    }

    /// Reads each [`READ_EVERY`] whether its keeper released this
    /// node's machine, by root's file, and asks for its stop where
    /// nothing has been on it for [`QUIET`] together, its request
    /// laid in `state`, the node's state folder.
    async fn asks_once_released(self, state: PathBuf) {
        let mut count = Count::default();
        let mut every = super::super::ticking(READ_EVERY);
        let root = (Path::new(stops_itself::ARMS_AT), super::armed::ROOT);
        loop {
            every.tick().await;
            self.released_as(root, &mut count, &state).await;
        }
    }

    /// What keeps this node's own machine up as of `now`, its
    /// keeper having released it ([`kept`]): by its record measured
    /// now and what the node holds of it, but for the taints under
    /// `tolerates`.
    fn keeps_released_up(&self, now: Timestamp, tolerates: &[String]) -> Vec<String> {
        let (seen, own) = self.weighs_itself(now);
        kept(seen, &own, tolerates, now)
    }

    /// One reading by the file at `file`, taken as `owner`'s:
    /// root's, but for a test, what keeps the machine up weighed by
    /// the node itself ([`Self::released_tolerating`]).
    pub(super) async fn released_as(&self, root: (&Path, u32), count: &mut Count, state: &Path) {
        let weighs =
            |node: &Self, tolerates: &[String]| node.keeps_released_up(Timestamp::now(), tolerates);
        self.released_tolerating(root, weighs, count, state).await;
    }

    /// One reading as [`Self::released_tolerating`] makes it, by a
    /// weighing that takes no taint the file tolerates.
    #[cfg(test)]
    pub(super) async fn released_by(
        &self,
        root: (&Path, u32),
        keeps: impl FnOnce(&Self) -> Vec<String> + Send,
        count: &mut Count,
        state: &Path,
    ) {
        let keeps = move |node: &Self, _: &[String]| keeps(node);
        self.released_tolerating(root, keeps, count, state).await;
    }

    /// One reading by the file at `file`, taken as `owner`'s, what
    /// keeps the machine up weighed by `keeps`, which is handed the
    /// keys of the taints that file tolerates: the node's own
    /// weighing, but for a test, since that reads the machine it
    /// runs on. Where the count has run ([`Count::takes`]) it keeps
    /// the asking's line and lays the request ([`done`]); none is
    /// made while one is under way or inside
    /// [`super::acts::ASKED_AGAIN_AFTER`] of the last.
    pub(super) async fn released_tolerating(
        &self,
        (file, owner): (&Path, u32),
        keeps: impl FnOnce(&Self, &[String]) -> Vec<String> + Send,
        count: &mut Count,
        state: &Path,
    ) {
        let (file, own) = (file.to_owned(), self.machine.clone());
        let reads = move || read_tolerating((&file, owner), &own, word_at);
        let (read, tolerates) = tokio::task::spawn_blocking(reads)
            .await
            .unwrap_or_else(|error| ((Err(error.to_string()), None), Vec::new()));
        count.tolerating(tolerates.clone());
        let (due, said) = count.takes(read, || keeps(self, &tolerates), Instant::now());
        for said in said {
            said!("{said}");
        }
        if !due || !count.judged.begin(&self.machine, Instant::now()) {
            return;
        }
        let (state, own) = (state.to_owned(), self.machine.clone());
        let at = Timestamp::now().to_string();
        let ended = tokio::task::spawn_blocking(move || done(&state, &at, &own))
            .await
            .unwrap_or_else(|error| Ended::Unlaid(error.to_string()));
        count.judged.end(&self.machine, Instant::now());
        said!("{}", said_of(&ended));
    }
}
