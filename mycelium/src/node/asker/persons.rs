//! What only the person's own login does.
//!
//! Some asks are the person's alone: freeing a quest an orchestrator
//! holds, carrying one in one act, saying which window a join is in.
//! Each is judged here by what the machine tells of the process that
//! asks ([`Processes::tell`]), and refused in words that end the same
//! way whoever asks, so a caller reads one refusal and not three.
//!
//! One asker is refused that its forebears tell as the person's: a
//! process in a service a command had the person's manager start
//! ([`commanded`]). The manager starts such a service itself, so no
//! pi stands above its processes, and a session starts one for any
//! run that must outlive it. A scope a command started keeps the
//! forebears of what runs in it, as a terminal's does, and a service
//! the machine declares is the person's, as a launcher's is, so
//! neither is refused. Like every telling here this fences habit: a
//! process of the account can write a unit the manager then reads as
//! declared.
//!
//! On a Mac one more is refused so: a process in a job its first
//! process has left ([`Told::Outlived`]), as what a session left
//! behind is and as the person's own shell is once its terminal
//! program has quit. Its refusal says that, and what is read as the
//! person's, since the person may be the one who reads it.
//!
//! So one word is taken of less than that telling: that the person
//! typed a sprout's words where it was asked, which a session reads
//! as the person's own say. It is taken only of an asker in a login
//! the machine keeps as made at its own screen and keys
//! ([`signed_in`]), which no process of the account arranges.

use std::fs;

use super::told::{OUTLIVED, READ_AS_THE_PERSONS};
use super::{Processes, Told, unit};

/// How a refusal of what only the person's own login `does` ends
/// ([`persons_own`]).
fn only_the_persons(does: &str) -> String {
    format!("so it can't {does}: only the person's own login does")
}

/// What an ask of what only the person's own login `does` is refused
/// with where the kernel names no process at its connection
/// ([`persons_own`]), for an ask that names its process before it is
/// judged.
#[must_use]
pub fn unnamed(does: &str) -> String {
    format!(
        "nothing names the process that asks, {}",
        only_the_persons(does)
    )
}

/// Whether process `asker` is the person's own login, as `processes` tell
/// it, as only the person frees a quest an orchestrator holds or carries
/// a quest in one act: what it may then `do`, as a person says it.
///
/// # Errors
///
/// When the asker is an agent's, or nothing can be told of it.
pub fn persons_own(asker: Option<i32>, processes: &Processes, does: &str) -> Result<(), String> {
    persons_own_or_agents(asker, processes, does).map_err(|(refused, _)| refused)
}

/// As [`persons_own`], each refusal with whether what asks was told
/// an agent's, from the one reading that refused it: for an ask whose
/// refusal is kept unless an agent made it.
///
/// # Errors
///
/// When the asker is an agent's, or nothing can be told of it.
pub fn persons_own_or_agents(
    asker: Option<i32>,
    processes: &Processes,
    does: &str,
) -> Result<(), (String, bool)> {
    let only = only_the_persons(does);
    let Some(pid) = asker else {
        return Err((unnamed(does), false));
    };
    match processes.tell(pid) {
        Told::Person => match commanded(pid, processes) {
            Some(unit) => Err((
                format!("{}, {only}. {ASK_AS_ITSELF}", a_commands(&unit)),
                true,
            )),
            None => Ok(()),
        },
        Told::Agent(unit) => Err((an_agents(&unit, does), true)),
        // An agent's for all its job tells, so it is kept as one's.
        Told::Outlived => Err((
            format!("{OUTLIVED} and can't {does}: {READ_AS_THE_PERSONS}"),
            true,
        )),
        Told::Untold | Told::Unasked => Err((
            format!("nothing could be read of the process that asks, {only}"),
            false,
        )),
    }
}

/// Whether process `asker` runs in a session a person signed in to
/// at the machine's own screen and keys, as `processes` tell its
/// control group and the machine keeps that login: what the
/// account's own processes can't arrange, as they arrange a unit of
/// the person's manager and their own forebears. Not so of a
/// process nothing names, of one whose control group can't be read
/// or is told in more than the one tree, and on a machine that
/// reads no control groups or that no person works on.
#[must_use]
pub fn signed_in(asker: Option<i32>, processes: &Processes) -> bool {
    let (Some(pid), Processes::Folder(procs)) = (asker, processes) else {
        return false;
    };
    let groups = fs::read_to_string(procs.join(pid.to_string()).join("cgroup"));
    let groups = groups.unwrap_or_default();
    let mut lines = groups.lines();
    let (Some(session), None) = (lines.next().and_then(unit::login), lines.next()) else {
        return false;
    };
    let run = procs.parent().map(|machine| machine.join("run"));
    run.is_some_and(|run| unit::made_at_the_machine(&run, session))
}

/// Whether an asker `seen` to be the person's own, or not, may
/// speak as the person where it is process `pid`: as it was seen,
/// but for one in a service a command started ([`commanded`]).
///
/// # Errors
///
/// When it was seen the person's and runs in such a service.
pub(super) fn speaks(seen: bool, pid: i32, processes: &Processes) -> Result<bool, String> {
    match commanded(pid, processes).filter(|_| seen) {
        Some(unit) => Err(format!(
            "{}, so it can't speak as the person: only the person's own login says what \
             they say. Say it from the session itself, in its own name",
            a_commands(&unit)
        )),
        None => Ok(seen),
    }
}

/// The service process `pid` runs in, where a command had the
/// person's service manager start it: named by the process's
/// control group ([`unit::service`]) and kept where that manager
/// keeps what a command has it start
/// ([`unit::started_by_a_command`]), under the folder of what stands
/// while the machine runs, beside the folder of its processes. None
/// of any other process, and none on a machine that reads no
/// control groups.
pub(super) fn commanded(pid: i32, processes: &Processes) -> Option<String> {
    let Processes::Folder(procs) = processes else {
        return None;
    };
    // A process whose control group can't be read is found in no
    // service: the kernel shows each live process its own, so one
    // unread has ended, or the folder read keeps none of it.
    let groups = fs::read_to_string(procs.join(pid.to_string()).join("cgroup")).ok()?;
    let (user, unit) = groups.lines().find_map(unit::service)?;
    let run = procs.parent()?.join("run");
    unit::started_by_a_command(&run, user, unit).then(|| unit.to_owned())
}

/// Why an asker is an agent's where it runs in a job its first
/// process has left, as a Mac's kernel tells it, in words a refusal
/// can end with: the person's own shell reads so too.
pub(super) const OUTLIVED_ITS_JOB: &str = "it outlived the program that started its job, as a \
                                           shell does whose terminal program quit: a new \
                                           terminal window is read as the person's own";

/// What a refusal of what only the person's own login does ends on
/// where a service a command started asks it: what its asker can do.
const ASK_AS_ITSELF: &str = "Ask it from the session itself, which is judged as the agent it is";

/// The most letters of a unit's name a refusal says, so that one
/// stays under 240 at the longest thing asked whatever the unit is
/// named.
const NAMED_TO: usize = 40;

/// How `unit`, a service a command started ([`commanded`]), is
/// named and told for what it is: its name plain, cut at
/// [`NAMED_TO`] letters with the cut marked.
pub(super) fn told(unit: &str) -> String {
    let plain = unit.escape_debug().to_string();
    let named: String = plain.chars().take(NAMED_TO).collect();
    let cut = if named.len() < plain.len() {
        "\u{2026}"
    } else {
        ""
    };
    format!("{named}{cut}, a unit a command started")
}

/// How a refusal of an ask from `unit`, a service a command started,
/// begins: by the unit, as it is [`told`].
fn a_commands(unit: &str) -> String {
    format!("this asks from {}", told(unit))
}

/// What an ask from the agents' unit `unit` of what only the person's
/// own login `does` is refused with ([`persons_own`]).
fn an_agents(unit: &str, does: &str) -> String {
    format!(
        "this asks from {unit}, an agent's, {}",
        only_the_persons(does)
    )
}

/// The agents' unit process `asker` runs in, as its control group
/// names it ([`Processes::unit_of`]), with what its ask of what only
/// the person's own login `does` is refused with ([`persons_own`]),
/// for an ask a program in such a unit may make of some things and
/// not of others. None of any other asker, an agent's told by its
/// forebears or by its machine among them: [`persons_own`] judges
/// those.
#[must_use]
pub fn agents_own(
    asker: Option<i32>,
    processes: &Processes,
    does: &str,
) -> Option<(String, String)> {
    let unit = processes.unit_of(asker?)?;
    let refused = an_agents(&unit, does);
    Some((unit, refused))
}
