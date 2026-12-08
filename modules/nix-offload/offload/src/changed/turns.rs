//! Turns at sending a `there --changed` run to a builder: so many from
//! this machine at once, and fewer to any one builder, the rest waiting
//! here for one. A machine that builds for itself takes its runs' turns
//! here too ([`here`]), as a builder would have, and turns away the run
//! past them rather than have it wait, unless the run asks to wait, as
//! the merge train's does, which nobody can take elsewhere: it waits
//! first in line, says who holds the turns, and gives up in the end. A
//! gate that builds asks to wait behind those, so a writer's fifth gate
//! takes its turn by itself rather than being sent off to be asked again.
//!
//! On 14 November, from 20:00, sessions started runs faster than the lent
//! builders ran them: 24 at once at most, against 9 to 17 earlier in the
//! day. No more finished in the hour, about 52 either way, so each run
//! only took longer, a median of 1,016 s against 470 to 700, and timing
//! subtests broke under the load. Nothing waited for a lent builder, so
//! the queue read empty and the overload showed only as load.

use std::fs;
use std::io;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// How many runs go from this machine to builders at once.
pub const AT_ONCE: u32 = 8;

/// How many of them go to any one builder.
pub const EACH: u32 = 4;

/// A turn: had, held while its files are, or not had because `host` was
/// full and the run may go to another builder instead.
#[derive(Debug)]
pub enum Turn {
    Had(Vec<fs::File>),
    Full,
}

/// A turn at sending a run to `host`, its files under `turns`: one of
/// [`AT_ONCE`] for this machine where the run is `counted`, as one to a
/// lent builder is, then one of [`EACH`] for `host`. Each is waited for
/// unless the run `moves`, when either being full gives [`Turn::Full`]
/// at once, so it goes to the next builder, a warm VM builder among them,
/// which keeps its own four and isn't counted. The machine's turn is
/// taken first and the builder's only while it's held, so no two runs
/// each wait on the other's. A turn whose file can't be used is said and
/// left out, as the uplink's are, so the run waits on the rest; one that
/// can't be had at all, its folder unwritable or none of its files usable,
/// is said, and the run goes on without it, keeping whichever of the two
/// can be had, so neither limit lifts the other.
pub fn sending(turns: &Path, host: &str, moves: bool, counted: bool) -> Turn {
    taken(turns, host, moves, counted).unwrap_or_else(|error| {
        eprintln!("nix-offload: couldn't wait for a turn at sending this: {error}");
        Turn::Had(Vec::new())
    })
}

/// What the turns of runs on a machine that builds for itself are named
/// by: no builder's, each of which is named `changed-` and its host.
const HERE: &str = "changed_here";

/// What the marks of runs waiting for one of those turns are named by.
const WAITING: &str = "changed_here-waits";

/// What the marks of runs waiting behind those are named by.
const BEHIND: &str = "changed_here-waits-behind";

/// What a run here is given: its turn, held while its files are, none of
/// them where it couldn't be had and the run goes on without; or why it
/// isn't run here, for its asker to take it to a machine with room.
#[derive(Debug)]
pub enum Here {
    Had(Vec<fs::File>),
    Away(String),
}

/// How a run that waits for a turn here waits: no longer than `longest`,
/// saying who holds the turns every `says`. One that waits `behind` the
/// runs kept to this machine, as a writer's gate does, holds where else
/// it could go, which it's told as it starts to wait.
#[derive(Clone, Debug)]
pub struct Waits {
    pub longest: Duration,
    pub says: Duration,
    pub behind: Option<String>,
}

impl Waits {
    /// An hour, said each minute. A gate here took 33 minutes at most
    /// beside three more, and any one of the four ending frees a turn, so
    /// an hour with none let go is four runs that hang, which the asker
    /// should hear of rather than wait out. `seconds`, a knob's, is the
    /// longest instead.
    pub fn within(seconds: Option<u64>) -> Self {
        Self {
            longest: Duration::from_secs(seconds.unwrap_or(3600)),
            says: Duration::from_secs(60),
            behind: None,
        }
    }

    /// These, waited behind the runs kept to this machine, by a run
    /// that could go to `elsewhere` instead.
    #[must_use]
    pub fn behind(self, elsewhere: String) -> Self {
        Self {
            behind: Some(elsewhere),
            ..self
        }
    }
}

/// A turn at running a run here, on a machine that builds for itself,
/// its files under `turns`: one of [`EACH`], as a lent builder takes of
/// one machine's. Until 4 December it took none, so as many evaluated
/// at once as were asked: a gate that took nine minutes alone took 14
/// to 33 beside three more. A session's isn't waited for: with all held
/// it's [`Here::Away`] at once, for its asker to take the run to a
/// machine with room, since a gate queued behind four is a queue, and
/// the load is to be spread. One that `waits` does, as merge-net's
/// train, its run again and main's keeper ask: no session reads their
/// words to take the run elsewhere, so turned away, a candidate fell
/// after half an hour and a run again was written down as a gate that
/// failed. While it waits it holds a mark, and a session's run that
/// finds one is turned away though a turn is free, so the turn let go
/// is the waiting run's and not whichever looked first; it says who
/// holds the turns as it starts to wait and every [`Waits::says`]
/// after, and past [`Waits::longest`] it's turned away too, saying who
/// held them, so four runs that hang don't stall the train unheard. A
/// turn that can't be had for another reason is said, and the run goes
/// on without it.
///
/// A run that waits behind those ([`Waits::behind`]) is a writer's gate
/// that builds, which changed-checks asks for by itself: until 8
/// December a fifth gate ended at once and its writer asked again, by
/// hand, until a turn was free. It takes no turn while a run kept to
/// this machine waits, so the train's place is as it was; it holds a
/// mark of its own, so a run that doesn't wait is turned away while it
/// does; it says where else it could go and how to be turned away
/// instead; and it gives up once the program that asked for it has
/// ended, since a gate nobody waits for would hold a turn for nobody.
/// Among runs waiting behind there is no order: whichever looks first
/// after a turn is let go has it.
pub fn here(turns: &Path, waits: Option<Waits>) -> Here {
    let asker = std::os::unix::process::parent_id();
    here_saying(
        turns,
        waits,
        &mut |line| eprintln!("nix-offload: {line}"),
        &|| std::os::unix::process::parent_id() != asker,
    )
}

/// [`here`], with `say` given each line it says and `left` asked whether
/// the program that asked for the run has ended.
fn here_saying(
    turns: &Path,
    waits: Option<Waits>,
    say: &mut dyn FnMut(&str),
    left: &dyn Fn() -> bool,
) -> Here {
    let had = fs::create_dir_all(turns).and_then(|()| match waits {
        None => moved(turns),
        Some(waits) => kept(turns, &waits, say, left),
    });
    match had {
        Ok(Ok(turn)) => {
            holding(&turn);
            Here::Had(vec![turn])
        }
        Ok(Err(why)) => Here::Away(why),
        Err(error) => {
            say(&format!(
                "couldn't take a turn at running this here: {error}"
            ));
            Here::Had(Vec::new())
        }
    }
}

/// A session's turn here, or why it has none: a run waits for the next,
/// or all are held.
fn moved(turns: &Path) -> io::Result<Result<fs::File, String>> {
    if someone_waits(turns, WAITING) {
        return Ok(Err(
            "a run kept to this machine waits for the next changed-checks turn here, so this \
             one isn't run here and doesn't wait"
                .to_owned(),
        ));
    }
    if someone_waits(turns, BEHIND) {
        return Ok(Err(
            "a run that came before this one waits for the next changed-checks turn here, so \
             this one isn't run here and doesn't wait"
                .to_owned(),
        ));
    }
    Ok(free(turns, HERE, EACH)?.0.ok_or_else(|| {
        format!(
            "this machine already runs {EACH} changed-checks runs of its own, so this one \
             isn't run here and doesn't wait"
        )
    }))
}

/// A turn here for a run that waits, if one is free: any, for a run
/// kept to this machine; for one `behind` those, none while one of
/// those waits, asked again with the turn in hand, since a kept run
/// that began to wait between the asking and the taking would
/// otherwise find its turn gone to a run behind it. A kept run that
/// looked and has yet to make its mark is still passed in that instant.
fn free_waiting(turns: &Path, behind: bool) -> io::Result<(Option<fs::File>, Vec<String>)> {
    if behind && someone_waits(turns, WAITING) {
        return Ok((None, Vec::new()));
    }
    let (turn, unusable) = free(turns, HERE, EACH)?;
    if behind && turn.is_some() && someone_waits(turns, WAITING) {
        return Ok((None, unusable));
    }
    Ok((turn, unusable))
}

/// A waiting run's turn here, or why it gave up: none was let go within
/// [`Waits::longest`], or it waits behind and `left` says its asker ended.
fn kept(
    turns: &Path,
    waits: &Waits,
    say: &mut dyn FnMut(&str),
    left: &dyn Fn() -> bool,
) -> io::Result<Result<fs::File, String>> {
    let behind = waits.behind.is_some();
    let (turn, unusable) = free_waiting(turns, behind)?;
    if let Some(turn) = turn {
        return Ok(Ok(turn));
    }
    if !unusable.is_empty() {
        say(&format!(
            "not every turn named {HERE} can be used ({}), so this waits on the rest",
            unusable.join("; ")
        ));
    }
    match &waits.behind {
        None => say(&format!(
            "this machine already runs {EACH} changed-checks runs of its own, and this one is \
             kept to it, so this waits its turn"
        )),
        Some(elsewhere) => say(&format!(
            "this machine already runs {EACH} changed-checks runs of its own, or a run kept to \
             it waits for the next turn, so this waits its turn behind any kept to it; \
             {elsewhere} could take it instead, and with {}=0 set it is turned away at once \
             rather than waiting",
            crate::there::WAITS_HERE.0
        )),
    }
    // Held until the turn is, so no session's run takes the one let go
    // between two looks of this one's; and from before the holders are
    // looked for, since that look holds each turn's file for an instant,
    // which a session's run would otherwise take for a turn held.
    let _mark = mark(turns, if behind { BEHIND } else { WAITING });
    say(&format!("the turns are held by {}", holders(turns)));
    let (began, mut said) = (Instant::now(), Instant::now());
    loop {
        if let (Some(turn), _) = free_waiting(turns, behind)? {
            return Ok(Ok(turn));
        }
        if behind && left() {
            return Ok(Err(
                "the program that asked for this run ended while it waited its turn here, \
                 so it isn't run here"
                    .to_owned(),
            ));
        }
        let waited = began.elapsed();
        if waited >= waits.longest {
            let none = if behind {
                "none came to it"
            } else {
                "none was let go"
            };
            return Ok(Err(format!(
                "this run waited {} s for a changed-checks turn here and {none} (held by {}), \
                 so it isn't run here",
                waited.as_secs(),
                holders(turns)
            )));
        }
        if said.elapsed() >= waits.says {
            said = Instant::now();
            say(&format!(
                "still waiting its turn after {} s; the turns are held by {}",
                waited.as_secs(),
                holders(turns)
            ));
        }
        // A run holds its turn for minutes, so half a second's lag in
        // taking a freed one costs nothing and keeps the wait cheap.
        thread::sleep(Duration::from_millis(500));
    }
}

/// Writes into `turn`, held, who holds it: this run's pid and the second
/// it took the turn, for a waiting run to say. Where it can't be written
/// the turn is held all the same, its holder unnamed.
fn holding(turn: &fs::File) {
    use std::os::unix::fs::FileExt;
    let from = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let words = format!(
        "pid {}, a changed-checks run here from {from}\n",
        std::process::id()
    );
    let _ = turn
        .set_len(0)
        .and_then(|()| turn.write_all_at(words.as_bytes(), 0));
}

/// Who holds the turns here, as each holder wrote it ([`holding`]): its
/// pid and how long it has held the turn. Only a turn held now is named,
/// since one let go keeps its last holder's words, and only by a holder
/// still running, as the uplink's turns are (`there::holders`).
fn holders(turns: &Path) -> String {
    use std::io::Read;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let named: Vec<String> = (1..=EACH)
        .filter_map(|turn| {
            let at = turns.join(format!("{HERE}-{turn}"));
            let mut file = crate::there::open_turn(&at, false).ok()?;
            if !crate::there::taken_elsewhere(&file) {
                return None;
            }
            let mut holder = String::new();
            file.read_to_string(&mut holder).ok()?;
            let holder = holder.trim();
            if !crate::there::still_running(holder) {
                return None;
            }
            let (who, from) = holder.split_once(", a changed-checks run here from ")?;
            let held = now.saturating_sub(from.parse().ok()?);
            Some(format!("{who} for {held} s"))
        })
        .collect();
    if named.is_empty() {
        "none of them named".to_owned()
    } else {
        named.join("; ")
    }
}

/// A waiting run's mark, one named `name`, held while its file is: one
/// of [`EACH`], so a fifth waiting at once waits unmarked behind those
/// four, as does one whose mark can't be made, which costs it only its
/// place in line.
fn mark(turns: &Path, name: &str) -> Option<fs::File> {
    free(turns, name, EACH).ok()?.0
}

/// Whether a run waits for a turn here, by a mark named `name` one holds.
fn someone_waits(turns: &Path, name: &str) -> bool {
    (1..=EACH).any(|mark| {
        let at = turns.join(format!("{name}-{mark}"));
        crate::there::open_turn(&at, false).is_ok_and(|file| crate::there::taken_elsewhere(&file))
    })
}

/// [`sending`]'s turn, or why it couldn't be had.
fn taken(turns: &Path, host: &str, moves: bool, counted: bool) -> io::Result<Turn> {
    fs::create_dir_all(turns)?;
    let mut held = Vec::new();
    let mut machines = None;
    if counted {
        let full = format!("{AT_ONCE} changed-checks runs already go out from this machine");
        match turn_of(turns, ("changed", AT_ONCE), moves, &full) {
            Ok(Some(turn)) => held.push(turn),
            Ok(None) => return Ok(Turn::Full),
            // The builder's turn is still taken, so its four still hold
            // where only the machine's eight can't.
            Err(error) => machines = Some(error),
        }
    }
    let name = format!("changed-{host}");
    let full = format!("{host} already runs {EACH} of this machine's changed-checks runs");
    let builders = match turn_of(turns, (&name, EACH), moves, &full) {
        Ok(Some(turn)) => {
            held.push(turn);
            None
        }
        Ok(None) => {
            if let Some(line) = unhad(host, counted, machines.as_ref(), None) {
                eprintln!("nix-offload: {line}");
            }
            return Ok(Turn::Full);
        }
        Err(error) => Some(error),
    };
    if let Some(line) = unhad(host, counted, machines.as_ref(), builders.as_ref()) {
        eprintln!("nix-offload: {line}");
    }
    Ok(Turn::Had(held))
}

/// What a run to `host`, `counted` among the machine's or not, says when
/// the machine's turns or the builder's can't be had, why each couldn't
/// given; said once, after both are known, so it never says one counts a
/// run that the next line says nothing counts. Nothing when both could.
fn unhad(
    host: &str,
    counted: bool,
    machines: Option<&io::Error>,
    builders: Option<&io::Error>,
) -> Option<String> {
    Some(match (machines, builders) {
        (None, None) => return None,
        (Some(machines), None) => format!(
            "this machine's turns can't be had ({machines}), so this run is counted only by \
             its builder's"
        ),
        (None, Some(builders)) if counted => format!(
            "{host}'s turns can't be had ({builders}), so this run holds only the machine's"
        ),
        (None, Some(builders)) => {
            format!("{host}'s turns can't be had ({builders}), so this run goes on without one")
        }
        (Some(machines), Some(builders)) => format!(
            "neither this machine's turns ({machines}) nor {host}'s ({builders}) can be had, \
             so this run goes on without one"
        ),
    })
}

/// One of the `count` turns named `name`, waited for while all are held,
/// saying so as `full` says it, unless the run `moves`, when none is
/// given; turns whose files can't be used are said once and left out.
fn turn_of(
    turns: &Path,
    (name, count): (&str, u32),
    moves: bool,
    full: &str,
) -> io::Result<Option<fs::File>> {
    let (turn, unusable) = free(turns, name, count)?;
    match turn {
        Some(turn) => Ok(Some(turn)),
        None if moves => Ok(None),
        None => {
            // Said only as it waits, as the uplink's are, so a run that
            // takes a free turn or moves on says nothing of a wait.
            if !unusable.is_empty() {
                eprintln!(
                    "nix-offload: not every turn named {name} can be used ({}), so this waits \
                     on the rest",
                    unusable.join("; ")
                );
            }
            eprintln!("nix-offload: {full}, so this waits its turn");
            waited(turns, name, count).map(Some)
        }
    }
}

/// One of `count` turns named `name` once one is free, looking again
/// every half second, so whichever waiter looks first after a run ends
/// takes its turn.
fn waited(turns: &Path, name: &str, count: u32) -> io::Result<fs::File> {
    loop {
        if let (Some(turn), _) = free(turns, name, count)? {
            return Ok(turn);
        }
        // A run holds its turn for minutes, so half a second's lag in
        // taking a freed one costs nothing and keeps the wait cheap.
        thread::sleep(Duration::from_millis(500));
    }
}

/// One of `count` turns named `name`, locked, if any is free, and why each
/// turn whose file couldn't be used couldn't: a turn is a file's lock, so
/// a run that dies gives its turn back with it. A turn's file is opened as
/// the uplink's are (`there::open_turn`), so none that's a link, a FIFO or
/// another file's second name is used. One bad file is left out rather
/// than ending the look, so the turns after it are still tried; only when
/// none can be used is it an error: ended at the first, one link among
/// them lifted the whole limit for every run while it stayed.
fn free(turns: &Path, name: &str, count: u32) -> io::Result<(Option<fs::File>, Vec<String>)> {
    let mut unusable = Vec::new();
    for turn in 1..=count {
        let at = turns.join(format!("{name}-{turn}"));
        let file = match crate::there::open_turn(&at, true) {
            Ok(file) => file,
            Err(why) => {
                unusable.push(why);
                continue;
            }
        };
        match file.try_lock() {
            Ok(()) => return Ok((Some(file), unusable)),
            Err(fs::TryLockError::WouldBlock) => {}
            Err(fs::TryLockError::Error(error)) => {
                unusable.push(format!("{}: {error}", at.display()));
            }
        }
    }
    if unusable.len() == count as usize {
        return Err(io::Error::other(unusable.join("; ")));
    }
    Ok((None, unusable))
}

#[cfg(test)]
mod tests;
