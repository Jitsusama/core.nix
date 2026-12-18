//! How an armed node asks another landing in the same emptying.
//!
//! A machine sends one machine only so many hyphae on its own word
//! ([`crate::carry::ordered::lands`]), and its node refuses the
//! carry of one more, whose session then stays. The program that
//! empties lands on one machine a run, so it says which sessions
//! stayed so: as a run closes it writes a file in its state folder
//! ([`LEFT`]), a row for each session whose last asking ended in
//! that refusal. The node takes the file away before each run, so
//! what it reads once a run ended well is that run's word alone
//! ([`left`]), and a program from before the file leaves none,
//! which reads as a machine emptied.
//!
//! Rows have the node run the program again in the same emptying,
//! for the sessions they name and no other, onto the first landing
//! the latest look named that is neither the machine emptied nor
//! one this emptying asked ([`Looked`]). A further run is a new
//! act, so it is judged as the first was, by what the latest look
//! left ([`Shared::lands_next`]): the run in flight runs on, and no
//! further one begins once the node is armed no more, root's file
//! says another program or none, the node is the one to empty no
//! more, the machine is this node's to empty no more or its cordon
//! is lifted. An emptying that ends with rows is not kept as
//! emptied, whatever ended it: the machine waits for no stop, and
//! is emptied again as one whose program ended badly is.
//!
//! Each run is given the program's whole time
//! ([`super::EMPTIED_WITHIN`]). The program takes back the orders
//! it left standing only as it closes, so a run cut short of its
//! own longest leaves an order that moves a session once the
//! emptying ended, read back by nobody. An emptying is bounded by
//! how many landings it asks instead ([`LANDINGS_MOST`]).
//!
//! What this costs, known: the machine left counts every carry its
//! record holds, so a landing that took no more takes none at the
//! next emptying either, whose first run is refused there again
//! before it moves on; and the next landing is the latest look's,
//! a minute old at the most, so one that filled since is asked all
//! the same, where the program lands nothing.

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Read as _};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use jiff::Timestamp;

use super::super::super::Shared;
use super::super::armed::ARMED;
use super::{Asked, Moved, SAID_MOST, STATE, With, kept, run};
use crate::store::Store;

/// The file, in the program's state folder, of the sessions a run
/// left since their machine sent the landing its most on its own
/// word: when, the machine left, the landing, the session's
/// address, its hypha and the refusal's words, a tab between.
const LEFT: &str = "another-landing.tsv";

/// How many bytes of that file are read at most: a row holds some
/// four hundred, so the sessions of one machine many times over.
const LEFT_HOLDS: u64 = 1 << 20;

/// How many bytes an address a row names holds at most.
const ADDRESS_LONGEST: usize = 32;

/// How many landings one emptying asks at the most. Each run has
/// the program's whole time, so this is what bounds an emptying:
/// eight, past the machines a session could land on in a pack of
/// a few, and a machine left with sessions past them is emptied
/// again by its next emptying.
pub(super) const LANDINGS_MOST: usize = 8;

/// What the latest look of an armed node left for an emptying under
/// way to read: nothing where the node is armed no more.
#[derive(Debug, Default, Clone)]
pub(in crate::node::stops_starts) struct Looked(Arc<Mutex<Option<Latest>>>);

/// How a look would empty a machine, none where it would empty
/// nothing, and the machines its reading named to land on.
#[derive(Debug)]
struct Latest {
    how: Option<With>,
    lands: Vec<String>,
}

impl Looked {
    /// Lays what a look of an armed node left: `how` it would empty
    /// a machine, and the machines its reading `lands` sessions on.
    pub(super) fn lay(&self, how: Option<With>, lands: &[String]) {
        let lands = lands.to_vec();
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(Latest { how, lands });
    }

    /// Lays that the node is armed no more.
    pub(super) fn none(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

/// The sessions a run left for another landing, by their addresses
/// in the order the file names them, each once, and the words the
/// first was refused in.
#[derive(Debug, PartialEq, Eq)]
struct Left {
    addresses: Vec<String>,
    said: String,
}

/// The first [`SAID_MOST`] bytes of `said`, to a character's end.
fn first_words(said: &str) -> String {
    let mut to = said.len().min(SAID_MOST);
    while !said.is_char_boundary(to) {
        to -= 1;
    }
    said[..to].to_owned()
}

/// Takes away the file a run left under `state`, so the next run's
/// is read for no other's.
fn forgets(state: &Path) -> io::Result<()> {
    match fs::remove_file(state.join(LEFT)) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// The sessions the program's file under `state` says a run left on
/// `machine` since it sent `to` its most on its own word, none
/// where there is no file or no row.
///
/// # Errors
///
/// When the file can't be read whole, holds a row that doesn't
/// read, one of another machine or landing, or one whose address is
/// other than letters and digits, [`ADDRESS_LONGEST`] at the most:
/// a row not read may be a session that stayed, and an address is
/// handed to the program as a word.
fn left(state: &Path, machine: &str, to: &str) -> io::Result<Option<Left>> {
    let file = match fs::File::open(state.join(LEFT)) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut text = String::new();
    file.take(LEFT_HOLDS.saturating_add(1))
        .read_to_string(&mut text)?;
    if text.len() as u64 > LEFT_HOLDS {
        return Err(io::Error::other("it holds more than is read of it"));
    }
    let (mut addresses, mut said) = (Vec::new(), None);
    for row in text.lines() {
        let parts: Vec<&str> = row.splitn(6, '\t').collect();
        let [_, from, onto, address, _, why] = parts[..] else {
            return Err(io::Error::other("a row of it doesn't read"));
        };
        if from != machine || onto != to {
            let wrong = "a row of it names another machine or landing";
            return Err(io::Error::other(wrong));
        }
        let named = (1..=ADDRESS_LONGEST).contains(&address.len())
            && address.bytes().all(|byte| byte.is_ascii_alphanumeric());
        if !named {
            return Err(io::Error::other("a row of it names no address"));
        }
        if !addresses.iter().any(|one| one == address) {
            addresses.push(address.to_owned());
        }
        said.get_or_insert_with(|| first_words(why));
    }
    Ok(said.map(|said| Left { addresses, said }))
}

/// `many` sessions, as a sentence counts them.
fn sessions(many: usize) -> String {
    if many == 1 {
        "1 session".to_owned()
    } else {
        format!("{many} sessions")
    }
}

/// What the node's log is told of a run that left `many` sessions
/// on `machine`, refused in the words `said` since it sent `to` its
/// most on its own word: that `next` is asked to take them, or `why`
/// no other landing is.
pub(super) fn said_left(
    machine: &str,
    (to, many, said): (&str, usize, &str),
    next: Result<&str, &str>,
) -> String {
    let (stayed, said) = (sessions(many), said.escape_debug());
    match next {
        Ok(next) => format!(
            "asks {next} to take {stayed} of {machine}, which its look would empty: \
             {machine} refused their carry to {to} for how many hyphae it sent {to} on \
             its own word: {said}"
        ),
        Err(why) => format!(
            "left {machine} up, which its look would empty: {stayed} stayed, {machine} \
             refusing their carry to {to} for how many hyphae it sent {to} on its own \
             word, and no other landing is asked, since {why}: {said}"
        ),
    }
}

impl<S: Store> Shared<S> {
    /// The landing the next run of the emptying `asked` goes to,
    /// having asked those `tried`, by what the latest look left in
    /// `looked`: the first it named that is neither the machine
    /// emptied nor one tried.
    ///
    /// # Errors
    ///
    /// Why no further run begins, the first of these that is so:
    /// the node is armed no more; its latest look would empty
    /// nothing with this emptying's program; the machine isn't this
    /// node's to empty ([`Self::empties_it`]); the machine is
    /// cordoned no longer; the emptying asked [`LANDINGS_MOST`]
    /// landings; the look names no landing it hasn't asked.
    fn lands_next(
        &self,
        asked: &Asked,
        looked: &Looked,
        tried: &BTreeSet<String>,
    ) -> Result<String, String> {
        let machine = asked.machine.as_str();
        let latest = looked.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(latest) = latest.as_ref() else {
            return Err("this node is armed no more".to_owned());
        };
        if latest.how.as_ref() != Some(&asked.with) {
            return Err("its latest look would empty nothing with this program".to_owned());
        }
        self.empties_it(machine)?;
        if !self.demand.cordoned().iter().any(|one| one == machine) {
            return Err(format!("{machine} is cordoned no longer"));
        }
        if tried.len() >= LANDINGS_MOST {
            return Err(format!(
                "it asked {LANDINGS_MOST} landings, its most in one emptying"
            ));
        }
        let next = (latest.lands.iter()).find(|one| *one != machine && !tried.contains(*one));
        next.cloned()
            .ok_or_else(|| "its latest look names no landing it hasn't asked".to_owned())
    }

    /// One run of the program of `asked` over its machine's
    /// sessions, those `only` names or every one where it names
    /// none, each to land on `to`, its state kept under `folder`:
    /// what an earlier run left for another landing is taken away,
    /// a line of the day's file says the program is begun, since it
    /// may run for hours and its end is kept only as it ends, and
    /// what this run left is read once it ended well.
    ///
    /// # Errors
    ///
    /// How the emptying ends where the run moved nothing the node
    /// can tell: the file couldn't be taken away or read, or the
    /// program ended badly.
    async fn runs_onto(
        &self,
        asked: &Asked,
        (to, only): (&str, &[String]),
        folder: &Path,
    ) -> Result<Option<Left>, Moved> {
        let unemptied = |code, said| Moved::Unemptied { code, said };
        let (state, machine) = (folder.join(STATE), asked.machine.as_str());
        let within = state.clone();
        let forgot = tokio::task::spawn_blocking(move || forgets(&within)).await;
        if let Err(error) = forgot.map_err(io::Error::other).and_then(|forgot| forgot) {
            let said = "what an earlier run left for another landing can't be taken away";
            return Err(unemptied(None, format!("{said}: {error}")));
        }
        let at = Timestamp::now().to_string();
        let line = serde_json::json!({
            "at": at,
            "machine": self.machine,
            "word": ARMED,
            "empty": machine,
            "to": to,
            "began": true,
        });
        kept(folder.to_owned(), at, line).await;
        let ran = run(&asked.with, &self.realm, (machine, to), only, folder).await;
        ran.map_err(|(code, said)| unemptied(code, said))?;
        let (of, onto) = (machine.to_owned(), to.to_owned());
        let read = tokio::task::spawn_blocking(move || left(&state, &of, &onto)).await;
        read.map_err(io::Error::other)
            .and_then(|read| read)
            .map_err(|error| {
                let said = "what it left for another landing can't be read";
                unemptied(Some(0), format!("{said}: {error}"))
            })
    }

    /// Empties the machine `asked` names: judged one this node may
    /// empty ([`Self::empties_it`]), and its sessions moved by the
    /// program, whose state is kept under `folder`, onto the landing
    /// asked and then, for the sessions a run says stayed since
    /// their machine sent that landing its most on its own word,
    /// onto each next one ([`Self::lands_next`]). Answers the
    /// landing last asked and how the emptying ended; the end of
    /// each run before the last is told the node's log and kept as
    /// a line of the day's file here.
    pub(super) async fn empties_onto_each(
        &self,
        asked: &Asked,
        looked: &Looked,
        folder: &Path,
    ) -> (Option<String>, Moved) {
        let machine = asked.machine.as_str();
        if let Err(why) = self.empties_it(machine) {
            return (asked.to.clone(), Moved::NotOurs(why));
        }
        let Some(mut to) = asked.to.clone() else {
            return (None, Moved::NoLanding);
        };
        let (mut only, mut tried) = (Vec::new(), BTreeSet::new());
        loop {
            tried.insert(to.clone());
            let left = match self.runs_onto(asked, (&to, &only), folder).await {
                Ok(Some(left)) => left,
                Ok(None) => return (Some(to), Moved::Emptied),
                Err(ended) => return (Some(to), ended),
            };
            let next = self.lands_next(asked, looked, &tried);
            let ended = Moved::Left {
                to: to.clone(),
                sessions: left.addresses.len(),
                said: left.said,
                next: next.as_ref().ok().cloned(),
                why: next.as_ref().err().cloned(),
            };
            let Ok(next) = next else {
                return (Some(to), ended);
            };
            self.keeps_end(machine, Some(&to), &ended, folder).await;
            (to, only) = (next, left.addresses);
        }
    }

    /// Tells the node's log how a run of `machine`'s emptying onto
    /// `to` `ended`, and keeps it as a line of the day's file in
    /// `folder`.
    pub(super) async fn keeps_end(
        &self,
        machine: &str,
        to: Option<&str>,
        ended: &Moved,
        folder: &Path,
    ) {
        said!("{}", ended.said(machine));
        let at = Timestamp::now().to_string();
        let line = serde_json::json!({
            "at": at,
            "machine": self.machine,
            "word": ARMED,
            "empty": machine,
            "to": to,
            "ended": ended,
        });
        kept(folder.to_owned(), at, line).await;
    }
}
