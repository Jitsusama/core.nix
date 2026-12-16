//! What a follower's watch would do by the verdict it holds of the
//! pack ([`super::VerdictHeld`]): stop the machine named where it holds
//! no session, empty it where it holds some, or start one more. Said
//! in the lines a follower keeps and nothing more: nothing stops,
//! empties or starts a machine by a reading. It is a dry run of the
//! stopping and starting of machines by demand, so a day of kept
//! lines says what that would have done before anything does it.
//!
//! One more is said as soon as it is held, since a run that waits is
//! the dearer. One fewer is said only once the watch has held it of
//! the same machine, line after line, for [`QUIET_SECONDS`]: a held
//! verdict looks back ten minutes, and a machine stopped on ten quiet
//! minutes is started again by the next burst. It is said to stop
//! only where it holds no session and has no work in hand either, as
//! a run lent to it ([`IN_HAND`]), and the count is of lines read:
//! minutes no line was read in begin it again ([`MISSED_SECONDS`]).
//!
//! What a line says a machine holds is what the follower's node
//! knows of it, never the machine's own word in the act: whatever
//! stops a machine by this asks the machine first.

use serde::{Deserialize, Serialize};

use super::pack::Verdicts;
use super::{Pack, Verdict};

/// How long a watch holds one fewer of the same machine, unbroken,
/// before it says what it would do with it: twenty minutes. Replayed
/// over two days of a realm's kept readings, ten made a quarter more
/// starts than twenty and an hour kept one machine more for a third
/// fewer.
pub const QUIET_SECONDS: i64 = 1200;

/// How many cores taken on a machine that holds no session say it
/// has work in hand, as a run lent to it: one whole core, which a
/// machine that only keeps itself doesn't take. The least a run in
/// hand is counted as taking, so a machine whose run sleeps has it.
pub const IN_HAND: f64 = crate::placement::HELD;

/// How long after the line before it a line may be read and still
/// follow it unbroken: two and a half minutes, one line missed of
/// those a follower keeps each minute. Past that the minutes between
/// were read by nobody, and nothing is said on them.
pub const MISSED_SECONDS: i64 = 150;

/// What a watch would do by the verdict it holds, as a kept line
/// says it. One with a part this build doesn't know isn't read, so
/// reads as none said: a later build may mean more by it than this
/// one would act on rightly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Would {
    /// The act.
    pub act: Act,
    /// The machine it would stop or empty: none where it would start
    /// one, since a reading knows no machine that is stopped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    /// When the watch began to hold what it acts on, unbroken, as the
    /// line read then said its time.
    pub since: String,
    /// The machines that may go at once with `machine`, the
    /// emptiest first ([`Unbroken::take`]): left out where none may.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub abreast: Vec<String>,
}

impl Would {
    /// What a line says of it after what its watch holds, `named`
    /// drawing a machine's name as a line may print it. Its `since`
    /// is said by its day and minute where it is a time, since one
    /// more may be held past midnight, and left out where it isn't,
    /// and one that would stop or empty no machine it names says
    /// nothing.
    pub(super) fn said(&self, named: impl Fn(&str) -> String) -> String {
        let (act, held) = match (self.act, self.machine.as_deref().map(named)) {
            (Act::Stop, Some(machine)) => (
                format!("would stop {machine}, which holds no session"),
                "as held",
            ),
            (Act::Empty, Some(machine)) => {
                (format!("would empty {machine} and then stop it"), "held")
            }
            (Act::Start, _) => ("would start one more".to_owned(), "held"),
            (Act::Stop | Act::Empty, None) => return String::new(),
        };
        let since = self.since.parse::<jiff::Timestamp>().map_or_else(
            |_| String::new(),
            |since| {
                let since = since.strftime("%-d %b %H:%MZ");
                format!(", {held} unbroken since {since}")
            },
        );
        format!("; by that it {act}{since}, and nothing is done by this")
    }
}

/// An act a watch would do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    /// Stop the machine: it holds no session.
    Stop,
    /// Empty the machine: it holds sessions, which would move first.
    Empty,
    /// Start one more machine.
    Start,
}

/// What a follower's watch keeps of the pack from line to line: what
/// it counts of the verdict, and what it has held unbroken.
#[derive(Debug, Default)]
pub struct Packs {
    verdicts: Verdicts,
    unbroken: Unbroken,
}

impl Packs {
    /// Takes in a line's `pack`, the line read `at`, and writes into
    /// it what is held of its verdict ([`Verdicts::take`]) and what
    /// the watch would do by that ([`Unbroken::take`]). A line with
    /// no pack is counted as one that holds nothing.
    pub fn hold(&mut self, mut pack: Option<&mut Pack>, at: &str) {
        let held = self.verdicts.take(pack.as_deref(), at.parse().ok());
        if let Some(pack) = pack.as_deref_mut() {
            pack.held = Some(held);
        }
        let would = self.unbroken.take(pack.as_deref(), at);
        if let Some(pack) = pack {
            pack.would = would;
        }
    }
}

/// What a watch has held of the pack, line after line.
#[derive(Debug, Default)]
pub struct Unbroken {
    held: Option<Held>,
}

/// A verdict held unbroken: the verdict, the machine it names,
/// whether that machine holds sessions where the pack says, the
/// time of the first line that held them, as that line said it and
/// as read, the time of the last, and those every one of them said
/// could go with the machine ([`with`]).
#[derive(Debug)]
struct Held {
    verdict: Verdict,
    machine: Option<String>,
    holds: Option<bool>,
    since: String,
    began: jiff::Timestamp,
    last: jiff::Timestamp,
    abreast: Vec<String>,
}

/// Those `pack` says could go together with `machine`, the emptiest
/// first: the first `fewer` of its `emptiest_first`, less `machine`.
fn with(pack: Option<&Pack>, machine: Option<&String>) -> Vec<String> {
    let could = pack.map_or(&[][..], |pack| &pack.emptiest_first);
    let together = pack.and_then(|pack| pack.fewer).unwrap_or(0);
    let others = |name: &&String| Some(*name) != machine;
    could
        .iter()
        .take(together)
        .filter(others)
        .cloned()
        .collect()
}

impl Unbroken {
    /// Takes in what a line's `pack` holds, the line read `at`,
    /// answering what the watch would do now. It would start one as
    /// soon as one more is held. It would stop or empty the machine
    /// one fewer names once that has been held of it in every line
    /// since one read [`QUIET_SECONDS`] before this or earlier: stop
    /// where each of those lines says it holds no session and has
    /// under [`IN_HAND`] of its cores taken, empty where each says
    /// it holds some. A line that holds nothing, holds that they
    /// stay as they are, names another machine or was read at no
    /// time it says, before the line it follows, or more than
    /// [`MISSED_SECONDS`] after it, breaks the count, which begins
    /// again with the next that holds. So does one in which the
    /// machine holds sessions where it held none, or none where it
    /// held some: a machine just emptied is quiet for the whole of
    /// the count before it would stop, and a line that reads its
    /// sessions wrongly for a minute stops nothing. A machine with
    /// no session and work in hand is neither to stop nor to empty,
    /// and a pack whose emptiest isn't the machine held says nothing
    /// of that machine, so each breaks the count too. Beside a stop
    /// or an emptying it names those that may go at once with the
    /// machine: each that every line of the count said could go
    /// together with it ([`with`]), as this line orders them, since
    /// any of a set the others would carry the going of is carried
    /// with fewer gone.
    pub fn take(&mut self, pack: Option<&Pack>, at: &str) -> Option<Would> {
        let Ok(read) = at.parse::<jiff::Timestamp>() else {
            self.held = None;
            return None;
        };
        let watched = pack.and_then(|pack| pack.held.as_ref());
        let verdict = watched.and_then(|watched| watched.verdict);
        let Some(verdict) = verdict.filter(|verdict| *verdict != Verdict::AsIs) else {
            self.held = None;
            return None;
        };
        let machine = watched.and_then(|watched| watched.machine.clone());
        let emptiest = pack.and_then(|pack| pack.emptiest.as_ref());
        let named = emptiest.filter(|one| Some(&one.machine) == machine.as_ref());
        let holds = named.map(|one| one.sessions > 0);
        let at_work = named.is_some_and(|one| one.sessions == 0 && one.cores_taken >= IN_HAND);
        if verdict == Verdict::OneFewer && (holds.is_none() || at_work) {
            self.held = None;
            return None;
        }
        let unbroken = self.held.take().filter(|held| {
            held.verdict == verdict
                && held.machine == machine
                && held.holds == holds
                && held.last <= read
                && read.duration_since(held.last).as_secs() <= MISSED_SECONDS
        });
        let mut abreast = with(pack, machine.as_ref());
        let held = self.held.insert(match unbroken {
            Some(held) => {
                abreast.retain(|name| held.abreast.contains(name));
                Held {
                    last: read,
                    abreast,
                    ..held
                }
            }
            None => Held {
                verdict,
                machine: machine.clone(),
                holds,
                since: at.to_owned(),
                began: read,
                last: read,
                abreast,
            },
        });
        let would = |act, machine, abreast| Would {
            act,
            machine,
            since: held.since.clone(),
            abreast,
        };
        if verdict == Verdict::OneMore {
            return Some(would(Act::Start, None, Vec::new()));
        }
        let machine = machine?;
        if read.duration_since(held.began).as_secs() < QUIET_SECONDS {
            return None;
        }
        let act = if holds? { Act::Empty } else { Act::Stop };
        Some(would(act, Some(machine), held.abreast.clone()))
    }
}

#[cfg(test)]
mod tests;
