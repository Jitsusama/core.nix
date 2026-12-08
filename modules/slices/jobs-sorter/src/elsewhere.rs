//! Follows whether a call is on on another of the person's machines, such
//! as a laptop at the same desk, so a call there brakes builds and jobs
//! here as a call here does, though not the agents a call here brakes
//! too (`brake_for_calls` in src/main.rs).
//!
//! A meeting begun on one machine is often carried on on another, and its
//! person is the same: the machine left beside it went on loading their
//! network and fans, unbraked, for the whole call. Each machine's mycelium
//! node runs a-call-is-on as a probe and says what it answered, as
//! `reached.call`, in the machine's record, which every node of the realm
//! hears from its peers (modules/mycelium). This asks this machine's own
//! node for those records, every realm whose socket it serves, on a thread
//! of its own so the sorter's loop never waits on it.
//!
//! It reads strictly, and fails open: only a literal `true`, in a record
//! measured lately, is a call. A machine that can't be reached, a record
//! gone stale, a probe that couldn't tell and anything else unreadable is
//! no call, so nothing elsewhere can brake builds here for ever. A call
//! heard stands two minutes past its last yes, so one probe that ran past
//! its time doesn't let go mid-call.

use calls::elsewhere::seconds_of;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// How often the node is asked: its records are measured each minute, and
/// each probe is run every thirty seconds.
const EVERY: Duration = Duration::from_secs(30);

/// How long a node has to answer before it counts as saying nothing.
const ASK_WITHIN: Duration = Duration::from_secs(10);

/// How old a record may be, in seconds, and still say a call is on: three
/// of its minutes, so one late measure doesn't drop a call, while a machine
/// gone quiet stops braking here within a few minutes.
const FRESH: i64 = 180;

/// How long a call heard elsewhere stands past its last yes.
pub const HELD: Duration = Duration::from_secs(120);

/// Where the kernel keeps this machine's host name.
const HOSTNAME: &str = "/proc/sys/kernel/hostname";

/// What follows for builds when this machine's own record can't be told
/// from a peer's, as each line saying why ends.
const BRAKED_PAST_ITS_OWN: &str =
    "so this machine's own call record brakes builds as a call elsewhere would";

/// What mends a host name that gives no name, once it does: the sorter
/// reads it only at its start.
const A_RESTART: &str = "restarting the sorter with systemctl --user restart jobs-sorter";

/// How many rounds running a node held to list this machine twice may go
/// without listing it before it is let go, on the round after: a call a
/// record it listed as this machine said is no longer held by then, past
/// [`HELD`]. Whether the main loop has let the brake go is its own to say,
/// as it says when it can't. A socket gone, or a sockets folder that can't
/// be read, is such a round too, so neither is said as a mend.
const UNHEARD_AT_MOST: u32 = 4;

/// Whether a call was heard elsewhere lately, as the thread last heard.
pub struct Elsewhere {
    heard: Arc<Mutex<Heard>>,
}

impl Elsewhere {
    /// Starts asking `mycelium` for the records of every realm whose node's
    /// socket is in `sockets`.
    pub fn follow(sockets: &Path, mycelium: &Path) -> Elsewhere {
        let heard = Arc::new(Mutex::new(Heard::default()));
        let hearing = Arc::clone(&heard);
        let (sockets, mycelium) = (sockets.to_path_buf(), mycelium.to_path_buf());
        // The node's answer holds this machine's own record too, whose call
        // the sorter already hears from the sound server.
        let (here, unnamed) = named_here(fs::read(HOSTNAME));
        if let Some(unnamed) = unnamed {
            eprintln!("jobs-sorter: {unnamed}");
        }
        let followed = thread::Builder::new()
            .name("calls-elsewhere".into())
            .spawn(move || follow(&sockets, &mycelium, &here, &hearing));
        if let Err(error) = followed {
            eprintln!("jobs-sorter: calls elsewhere can't be followed: {error}");
        }
        Elsewhere { heard }
    }

    /// Whether a call elsewhere stands `now`.
    pub fn on(&self, now: Instant) -> bool {
        self.heard
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .on(now)
    }
}

/// When a call was last heard elsewhere.
#[derive(Debug, Default)]
pub struct Heard {
    yes: Option<Instant>,
}

impl Heard {
    /// Takes what one round of asking said, `yes` when some machine said a
    /// call is on, at `at`.
    pub fn hear(&mut self, yes: bool, at: Instant) {
        if yes {
            self.yes = Some(at);
        }
    }

    /// Whether a call stands `now`: one heard in the last [`HELD`].
    pub fn on(&self, now: Instant) -> bool {
        self.yes
            .is_some_and(|yes| now.saturating_duration_since(yes) < HELD)
    }
}

/// The name this machine's node goes by, from what reading the kernel's
/// `hostname` gave, and when that is none, the line saying why: the read's
/// own error, a name that is empty, or the name as read, which cuts to
/// nothing at its first dot. The name is read once, at the sorter's start,
/// so each mend says it needs the sorter restarted.
fn named_here(hostname: io::Result<Vec<u8>>) -> (String, Option<String>) {
    match hostname {
        Err(error) => (
            String::new(),
            Some(format!(
                "this machine's host name can't be read from {HOSTNAME} ({error}), \
                 {BRAKED_PAST_ITS_OWN}; once it reads, {A_RESTART} mends it"
            )),
        ),
        Ok(hostname) => {
            let here = own_name(&hostname);
            let read = String::from_utf8_lossy(&hostname);
            let read = read.trim();
            let why = here.is_empty().then(|| {
                if read.is_empty() {
                    format!(
                        "this machine's host name is empty, {BRAKED_PAST_ITS_OWN}; setting \
                         one, then {A_RESTART}, mends it"
                    )
                } else {
                    format!(
                        "this machine's host name, {read:?}, holds nothing before its first \
                         dot, {BRAKED_PAST_ITS_OWN}; one that opens with no dot, then \
                         {A_RESTART}, mends it"
                    )
                }
            });
            (here, why)
        }
    }
}

/// The name this machine's node goes by, from the kernel's `hostname`:
/// up to its first dot, read lossily, as mycelium's node names itself and
/// as calls' `judge` holds its own record, so a dotted host's own record
/// isn't heard as a call elsewhere, braking builds past its own call's end.
fn own_name(hostname: &[u8]) -> String {
    let whole = String::from_utf8_lossy(hostname);
    let whole = whole.trim();
    whole
        .split_once('.')
        .map_or(whole, |(short, _)| short)
        .to_owned()
}

/// What one node's answer says to the sorter.
#[derive(Clone, Debug, Default, PartialEq)]
struct Answered {
    /// A call is on on a machine but this one.
    call: bool,
    /// A list held more than one record written as this machine, so none
    /// was passed over as its own.
    here_twice: bool,
    /// A list held this machine at all, so what it says of how often
    /// stands: a node lists its own machine first, so a refusal, an empty
    /// answer, one that isn't JSON or a list without it says nothing.
    here_listed: bool,
}

/// What a node's answer to `mycelium machines` says: whether a call is on
/// on any machine but `here` whose record was measured within [`FRESH`] of
/// `now`, in seconds since the epoch, whether its list holds `here` twice,
/// and whether it listed `here` at all. Only a literal `true` under
/// `reached.call` counts. The answer is a JSON document a line, its
/// machines' and then its builders', read up to the first that isn't JSON.
///
/// This machine's record is passed over as calls' `judge` passes it: when
/// it is the one record in its list written as `here`, of any age. A node
/// lists its own machine once and drops any other of its name, so a second
/// is a peer that can't be told from it, whose call brakes all the same.
/// An empty `here` is no machine, as when this one's name can't be read.
fn answered(answer: &str, now: i64, here: &str) -> Answered {
    let as_here = |machine: &Value| !here.is_empty() && machine["name"].as_str() == Some(here);
    let mut said = Answered::default();
    for machines in serde_json::Deserializer::from_str(answer)
        .into_iter::<Value>()
        .map_while(Result::ok)
        .filter_map(|document| document["Ok"]["Machines"].as_array().cloned())
    {
        let written_here = machines.iter().filter(|machine| as_here(machine)).count();
        said.here_listed |= written_here > 0;
        said.here_twice |= written_here > 1;
        said.call |= machines.iter().any(|machine| {
            let measured = machine["measured_at"].as_str().and_then(seconds_of);
            let fresh = measured.is_some_and(|at| (now - FRESH..=now + 60).contains(&at));
            let elsewhere = !(written_here == 1 && as_here(machine));
            elsewhere && fresh && machine["reached"]["call"] == Value::Bool(true)
        });
    }
    said
}

/// The realms whose node last listed this machine twice, so what follows
/// is said as it begins and as it ends, not every round: the brake's own
/// line names a call on another machine while this one's own record is
/// what brakes.
#[derive(Debug, Default)]
struct Twice {
    /// Each realm held to list it twice, by how many rounds running its
    /// node has since gone unheard.
    realms: BTreeMap<String, u32>,
}

/// How a realm's node came to stand, for [`Twice`].
enum Change {
    /// It lists this machine twice, where it didn't.
    Begun,
    /// It lists this machine once again.
    Ended,
    /// It went unheard past [`UNHEARD_AT_MOST`] rounds running.
    Silent,
}

impl Twice {
    /// What to say of one round's `answers`, each by its realm, written as
    /// `here`: a line for each realm whose node came to list it twice,
    /// lists it once again, or is let go, unheard past [`UNHEARD_AT_MOST`]
    /// rounds running; nothing for a realm as it was. A realm missing from
    /// `answers`, or whose answer doesn't list this machine, is unheard
    /// that round, so one missed ask says nothing. Onsets are said first,
    /// so a let-go line naming the realms that last listed it twice names
    /// none not yet said.
    fn said(&mut self, answers: &[(String, Answered)], here: &str) -> Vec<String> {
        let mut realms: Vec<String> = answers
            .iter()
            .map(|(realm, _)| realm)
            .chain(self.realms.keys())
            .cloned()
            .collect();
        realms.sort();
        realms.dedup();
        let mut changed = Vec::new();
        for realm in realms {
            let twice = answers
                .iter()
                .find(|(each, answered)| *each == realm && answered.here_listed)
                .map(|(_, answered)| answered.here_twice);
            let change = match (twice, self.realms.get(&realm).copied()) {
                (Some(true), held) => {
                    self.realms.insert(realm.clone(), 0);
                    held.is_none().then_some(Change::Begun)
                }
                (Some(false) | None, None) => None,
                (Some(false), Some(_)) => Some(Change::Ended),
                (None, Some(unheard)) if unheard >= UNHEARD_AT_MOST => Some(Change::Silent),
                (None, Some(unheard)) => {
                    self.realms.insert(realm.clone(), unheard + 1);
                    None
                }
            };
            if let Some(change) = change {
                if !matches!(change, Change::Begun) {
                    self.realms.remove(&realm);
                }
                changed.push((realm, change));
            }
        }
        changed.sort_by_key(|(_, change)| !matches!(change, Change::Begun));
        let still = self.still(", so this machine's own call record is passed over again");
        let unseen = self.still(", and no record it listed as this machine is held as a call now");
        let rounds = UNHEARD_AT_MOST + 1;
        let seconds = EVERY.as_secs() * u64::from(rounds);
        changed
            .into_iter()
            .map(|(realm, change)| match change {
                Change::Begun => format!(
                    "the {realm:?} realm's node lists more than one machine as {here:?}, \
                     {BRAKED_PAST_ITS_OWN}, until it lists one"
                ),
                Change::Ended => {
                    format!("the {realm:?} realm's node lists one machine as {here:?} again{still}")
                }
                Change::Silent => format!(
                    "the sorter hasn't heard the {realm:?} realm's node list {here:?} in \
                     {rounds} rounds running, {seconds} s at the least, so it is no longer \
                     said to list it twice{unseen}; mycelium --realm REALM machines, with \
                     REALM the realm let go, says what it answers"
                ),
            })
            .collect()
    }

    /// What follows, said after a realm let go: `none` when no realm is
    /// held, or which realms last listed it twice, some perhaps unheard
    /// since. A realm let go unheard says nothing was passed over, since
    /// nothing of it was read.
    fn still(&self, none: &str) -> String {
        let held: Vec<String> = self
            .realms
            .keys()
            .map(|realm| format!("{realm:?}"))
            .collect();
        match held.as_slice() {
            [] => none.to_owned(),
            [realm] => format!(", while the {realm} realm's node last listed it more than once"),
            many => format!(
                ", while the nodes of the {} realms last listed it more than once",
                many.join(", ")
            ),
        }
    }
}

/// Asks each realm's node in `sockets`, every [`EVERY`], into `heard`,
/// saying when one comes to list `here` twice and when it is let go.
/// Every realm is asked each round, though one yes is enough to brake, so
/// a node listing this machine twice is heard whichever realm it serves.
fn follow(sockets: &Path, mycelium: &Path, here: &str, heard: &Mutex<Heard>) {
    let mut twice = Twice::default();
    loop {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| i64::try_from(since.as_secs()).unwrap_or(0));
        let (lines, yes) = round(sockets, now, here, &mut twice, |realm, socket| {
            ask(mycelium, realm, socket)
        });
        for line in lines {
            eprintln!("jobs-sorter: {line}");
        }
        heard
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .hear(yes, Instant::now());
        thread::sleep(EVERY);
    }
}

/// One round of [`follow`] at `now`: each realm in `sockets` asked with
/// `asked`, what `twice` says of their answers, and whether any heard a
/// call elsewhere. A round with no answer, its folder unread or every
/// node silent, is still said over, so a held realm is let go in time.
fn round(
    sockets: &Path,
    now: i64,
    here: &str,
    twice: &mut Twice,
    asked: impl Fn(&str, &Path) -> Option<String>,
) -> (Vec<String>, bool) {
    let answers: Vec<(String, Answered)> = realms(sockets)
        .into_iter()
        .filter_map(|(realm, socket)| {
            let answer = asked(&realm, &socket)?;
            Some((realm, answered(&answer, now, here)))
        })
        .collect();
    let yes = answers.iter().any(|(_, answered)| answered.call);
    (twice.said(&answers, here), yes)
}

/// Each realm whose node's socket, `<realm>.sock`, is in `sockets`.
fn realms(sockets: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = fs::read_dir(sockets) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let path = entry.path();
            let realm = path
                .extension()
                .is_some_and(|extension| extension == "sock")
                .then(|| path.file_stem()?.to_str().map(str::to_owned))??;
            Some((realm, path))
        })
        .collect()
}

/// What `mycelium machines` says through `socket`, for `realm`, or none
/// when it can't run, fails or doesn't answer within [`ASK_WITHIN`].
fn ask(mycelium: &Path, realm: &str, socket: &Path) -> Option<String> {
    let mut asked = Command::new(mycelium)
        .arg("--realm")
        .arg(realm)
        .arg("machines")
        .arg("--socket")
        .arg(socket)
        .env_remove("MYCELIUM_REALM")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut out = asked.stdout.take()?;
    let reading = thread::spawn(move || {
        let mut answer = String::new();
        out.read_to_string(&mut answer).ok().map(|_| answer)
    });
    let deadline = Instant::now() + ASK_WITHIN;
    let status = loop {
        match asked.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(100)),
            _ => {
                let _ = asked.kill();
                let _ = asked.wait();
                break None;
            }
        }
    };
    let answer = reading.join().ok().flatten()?;
    status
        .filter(std::process::ExitStatus::success)
        .map(|_| answer)
}

#[cfg(test)]
mod tests;
