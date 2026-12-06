//! What the machine is busy with, as its `refuse_while` commands say: a
//! call, someone at the keys, a Mac short of memory. Each command answers as
//! `test` does, 0 busy and 1 not, and anything else, or no answer within
//! 30 seconds, counts as busy, since it couldn't tell. An answer that
//! can't tell ends with the command's last word on its error stream, and a
//! busy one only where that word says why, as a Mac's memory check's
//! readings do, never a call check's caution beside. An update asks at
//! three moments, each reading only the commands meant for it: as an ask
//! comes and before a switch (`now`), as the follower's ask comes, before
//! anything is fetched (`at_the_ask`), and while a built switch the
//! follower asked for waits for nobody at the machine (`quiet`). There
//! each command is told the system that would switch, as
//! `UPDATE_TO_MAIN_SYSTEM` in its environment, so it can judge what the
//! switch would stop or restart rather than only whether someone is here.

use crate::config::{Busy, Config, Says};
use crate::run;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Where a command a switch waits on finds the system that would switch.
pub const SYSTEM: &str = "UPDATE_TO_MAIN_SYSTEM";

/// How long a busy command has to answer before it counts as busy.
const BUSY_WITHIN: Duration = Duration::from_secs(30);

/// How often a busy command is looked at while it runs.
const BUSY_EVERY: Duration = Duration::from_millis(100);

/// How long a busy command's last word is waited for once it has ended,
/// should something it started still hold its error stream.
const SAID_WITHIN: Duration = Duration::from_secs(1);

/// The most of a busy command's last word a refusal carries.
const SAID_AT_MOST: usize = 200;

/// How often a built switch the follower asked for asks again whether
/// what it waits on is over, and the least of the longest it waits before
/// it ends with nothing switched, what it built kept in the store for the
/// next ask (`waits_at_most`).
const WAITS_EVERY: Duration = Duration::from_secs(1);
const WAITS_AT_MOST: Duration = Duration::from_hours(1);

/// How long after the last refusal a stretch of them ends, so the next
/// starts its count again: a refused follower asks again within a minute,
/// or at heads the machine already runs at its usual every, at most twenty
/// minutes on (`follow`), or for a system built elsewhere once its hold
/// and its door command have run (`follow::REFUSED_AGAIN`, asserted
/// under this), so a longer gap means another check refused first, or the
/// machine slept.
pub(crate) const A_STRETCH_ENDS_AFTER: u64 = 30 * 60;

/// What the machine is busy with, when any of its busy commands says so,
/// as an ask comes, once it has built or before a waiting switch. Those a
/// follower waits on refuse nothing, and those that refuse the ask alone
/// are asked apart, refusing no switch.
pub fn now(config: &Config) -> Option<String> {
    config
        .refuse_while
        .iter()
        .filter(|busy| !busy.follower_waits && !busy.refuses_the_ask_alone)
        .find_map(|busy| is_busy(busy, None))
}

/// What the machine is busy with as an ask the follower alone made comes,
/// before anything is fetched, when any of its commands that refuse the
/// ask alone says so and hasn't refused asks for longer than it may. A
/// person's ask builds anyway: such a check spares their work a build
/// they didn't ask for, and one they ask for is theirs to make, as one to
/// mend the check itself may be.
pub fn at_the_ask(config: &Config, following: &dyn Fn() -> bool) -> Option<String> {
    // Who asked is looked at only where it matters, since each look reads
    // whether a person has joined the ask since.
    let mut checks = config
        .refuse_while
        .iter()
        .filter(|busy| !busy.follower_waits && busy.refuses_the_ask_alone)
        .peekable();
    if checks.peek().is_none() || !following() {
        return None;
    }
    // A person who joined while the check ran builds too.
    checks
        .find_map(|busy| refused_for_at_most(config, busy, is_busy(busy, None)))
        .filter(|_| following())
}

/// `why` the ask is refused, unless `busy` has refused asks for longer
/// than it may, when this one goes ahead, says so, and the count starts
/// again. When the stretch of refusals began, and when it last refused,
/// are kept in the state folder, under a name drawn from what it's busy
/// with; one it can't keep lets the ask go ahead, since the most it may
/// refuse couldn't be held to.
fn refused_for_at_most(config: &Config, busy: &Busy, why: Option<String>) -> Option<String> {
    let Some(most) = busy.refuses_at_most else {
        return why;
    };
    let name: String = busy
        .why
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let since = config.state.join(format!("refused-since-{name}"));
    let Some(why) = why else {
        let _ = fs::remove_file(&since);
        return None;
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    // A time from the future, as a clock set back leaves, starts the
    // stretch again rather than refusing until the clock reaches it.
    let began = fs::read_to_string(&since)
        .ok()
        .and_then(|text| {
            let mut times = text.split_whitespace().map(str::parse::<u64>);
            Some((times.next()?.ok()?, times.next()?.ok()?))
        })
        .filter(|&(began, last)| began <= last && last <= now && now - last <= A_STRETCH_ENDS_AFTER)
        .map_or(now, |(began, _)| began);
    if now - began >= most {
        let _ = fs::remove_file(&since);
        eprintln!(
            "update-to-main: {why} for {} s of asks, so this one goes ahead",
            now - began
        );
        return None;
    }
    if let Err(e) = fs::write(&since, format!("{began} {now}\n")) {
        eprintln!(
            "update-to-main: {why}, but {} couldn't keep when that began ({e}), so this \
             ask goes ahead",
            since.display()
        );
        return None;
    }
    Some(why)
}

/// Waits, for a switch only the follower asked for, while any command a
/// follower waits on says someone is at the machine, each for as long as
/// it may hold the switch, and gives why it switches nothing once it has
/// waited an hour, or the longest of those, should one be longer. On 9
/// November a launcher stopped taking keys after five switches the
/// follower asked for in half an hour, each restarting the
/// desktop's shell under Joel's hands; and that evening no switch came for
/// two hours while he worked, with 26 merges waiting, so someone at the
/// keys holds it for 45 minutes and an open launcher the whole hour. A
/// person asking meanwhile, or a stop, ends the wait at once, but for what
/// every ask waits on: on 12 November a switch Joel's orchestrator asked for
/// restarted the shell while he typed into it, and the line was lost. Each
/// command is told `system`, the one that would switch.
///
/// While only the follower asked, each check's own longest wait counts
/// `held` as already waited: how long a command for a system built
/// elsewhere held it before it was asked for, on what the follower's
/// switch waits on (`clear`). Begun at nothing, a system held to a
/// check's longest wait and then asked for would wait it all again, so
/// someone staying at the machine held a switch twice as long as they
/// may. A person's ask counts none of it, nor does a check every ask
/// waits on, since anyone who may ask can say `follow`, and the hour,
/// or the longest any check may hold, is root's own, as are the seconds
/// it says it waited.
pub fn quiet(
    config: &Config,
    following: &dyn Fn() -> bool,
    system: &Path,
    held: Duration,
) -> Option<String> {
    let began = Instant::now();
    let longest = waits_at_most(&config.refuse_while);
    let mut said: Option<(String, &Busy)> = None;
    while !run::stopping() {
        let waited = began.elapsed();
        let follower = following();
        let counted = |busy: &Busy| {
            if follower && !busy.every_ask_waits {
                waited.saturating_add(held)
            } else {
                waited
            }
        };
        let Some((why, busy)) = config
            .refuse_while
            .iter()
            .filter(|busy| {
                busy.follower_waits
                    && (follower || busy.every_ask_waits)
                    && busy
                        .follower_waits_at_most
                        .is_none_or(|most| counted(busy) < Duration::from_secs(most))
            })
            .find_map(|busy| is_busy(busy, Some(system)).map(|why| (why, busy)))
        else {
            if let Some((_, busy)) = said {
                let counted = counted(busy);
                let before = if counted > waited {
                    format!(" beside {} s its command held it", held.as_secs())
                } else {
                    String::new()
                };
                eprintln!(
                    "the switch waited {} s{before}, and goes, as {}",
                    waited.as_secs(),
                    the_wait_ended(busy, counted, follower)
                );
            }
            return None;
        };
        if waited >= longest {
            return Some(format!(
                "{why} for {} minutes, so what was built waits in the store for the next ask",
                longest.as_secs() / 60
            ));
        }
        // Said again when why it waits changes, the words a check says
        // beside it included, but not each time a count or a time in
        // them does.
        let holds = without_its_numbers(&why);
        if said.as_ref().map(|(said, _)| said) != Some(&holds) {
            eprintln!("the switch waits while {why}");
            said = Some((holds, busy));
        }
        thread::sleep(WAITS_EVERY);
    }
    None
}

/// Why a switch to `system` that only the follower asked for would wait
/// now, if it would: each check that refuses an ask or a switch, and each
/// a built switch waits on while it may still hold it, `held` after the
/// first wait, read once. A command for a system built elsewhere asks it
/// before it copies that system in, so a system is copied only when its
/// switch may go in the same pass. On 6 December a copy of 136 MB crossed
/// a home line in one minute for a switch that then waited on its person,
/// and main moved past it before it ran. Each command is told `system`,
/// which needn't be in this store yet: `../while-here.sh` reads what it
/// would restart from what the command brought of it.
pub fn clear(refuse_while: &[Busy], system: &Path, held: Duration) -> Option<String> {
    refuse_while
        .iter()
        .filter(|busy| {
            (busy.follower_waits
                && busy
                    .follower_waits_at_most
                    .is_none_or(|most| held < Duration::from_secs(most)))
                || (!busy.follower_waits && !busy.refuses_the_ask_alone)
        })
        .find_map(|busy| is_busy(busy, Some(system)))
}

/// The longest a built switch's wait runs before it ends with nothing
/// switched: an hour, or the most any check the follower waits on may hold
/// it, whichever is longer. A check allowed three hours was cut off at the
/// hour and its count begun again at the next ask, so it never ran out
/// while someone stayed at the machine.
fn waits_at_most(refuse_while: &[Busy]) -> Duration {
    refuse_while
        .iter()
        .filter(|busy| busy.follower_waits)
        .filter_map(|busy| busy.follower_waits_at_most)
        .map(Duration::from_secs)
        .fold(WAITS_AT_MOST, Duration::max)
}

/// Why a wait last held by `busy` ended after `waited`, `follower` saying
/// whether only the follower has asked still: a person asked, its time ran
/// out, or its check no longer holds it, which a check of someone at
/// the machine does with the person still there when the switch would
/// restart nothing they use. K205V7 found on 5 December that the line
/// saying a switch goes named none of these, so a wait that ended for its
/// limit read the same as one Joel ended by leaving.
fn the_wait_ended(busy: &Busy, waited: Duration, follower: bool) -> String {
    if !follower && !busy.every_ask_waits {
        return "a person asked for it".to_owned();
    }
    match busy.follower_waits_at_most {
        Some(most) if waited >= Duration::from_secs(most) => {
            format!("it may wait {most} s at most while {}", busy.why)
        }
        _ => format!("the check that {} no longer holds it", busy.why),
    }
}

/// Why a switch waits, without the digits of a count or a time in it.
fn without_its_numbers(why: &str) -> String {
    why.chars().filter(|c| !c.is_ascii_digit()).collect()
}

/// What `busy` says the machine is busy with, if anything, telling it the
/// system that would switch, when there is one.
fn is_busy(busy: &Busy, system: Option<&Path>) -> Option<String> {
    let (program, args) = busy.command.split_first()?;
    let unsure = |why: String| Some(format!("it can't tell whether {}: {why}", busy.why));
    let mut command = Command::new(program);
    if let Some(system) = system {
        command.env(SYSTEM, system);
    }
    let mut child = match command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(e) => return unsure(format!("{program}: {e}")),
    };
    let said = last_said(child.stderr.take());
    let deadline = Instant::now() + BUSY_WITHIN;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return match status.code() {
                    // What a check that says why said is kept, as a Mac's
                    // readings are, so a refusal says why without the check
                    // run again; another's words are only beside it.
                    Some(0) if busy.says == Says::Why => {
                        Some(format!("{}{}", busy.why, saying(&said)))
                    }
                    Some(0) => Some(busy.why.clone()),
                    Some(1) => None,
                    _ => unsure(format!(
                        "`{}` ended {status}{}",
                        busy.command.join(" "),
                        saying(&said)
                    )),
                };
            }
            Ok(None) if Instant::now() < deadline => thread::sleep(BUSY_EVERY),
            Ok(None) => {
                // It's past answering; what it was doing no longer matters.
                let _ = child.kill();
                let _ = child.wait();
                return unsure(format!(
                    "`{}` didn't answer within {} s{}",
                    busy.command.join(" "),
                    BUSY_WITHIN.as_secs(),
                    saying(&said)
                ));
            }
            Err(e) => return unsure(e.to_string()),
        }
    }
}

/// The last line a busy command says on its error stream, read beside it
/// so a long one can't fill the pipe and stall it. A check that can't tell
/// says why there: on 14 November the meeting check refused a switch for
/// one of three reasons and the refusal named none, since the stream went
/// nowhere.
fn last_said(stream: Option<impl Read + Send + 'static>) -> Receiver<String> {
    let (send, said) = mpsc::channel();
    if let Some(stream) = stream {
        thread::spawn(move || {
            let last = BufReader::new(stream)
                .lines()
                .map_while(Result::ok)
                .filter(|line| !line.trim().is_empty())
                .last()
                .unwrap_or_default();
            let _ = send.send(last);
        });
    }
    said
}

/// A busy command's last word, as a refusal ends with it, or nothing when
/// it said none.
fn saying(said: &Receiver<String>) -> String {
    let last = said.recv_timeout(SAID_WITHIN).unwrap_or_default();
    let last = last.trim();
    if last.is_empty() {
        return String::new();
    }
    let cut: String = last.chars().take(SAID_AT_MOST).collect();
    format!(", saying {cut}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Someone at the machine, held for at most `at_most` seconds.
    fn someone_here(at_most: Option<u64>, every_ask_waits: bool) -> Busy {
        Busy {
            command: vec!["true".to_owned()],
            why: "someone is at the machine".to_owned(),
            follower_waits: true,
            follower_waits_at_most: at_most,
            every_ask_waits,
            refuses_the_ask_alone: false,
            refuses_at_most: None,
            says: Says::default(),
        }
    }

    #[test]
    fn a_wait_that_ran_out_says_how_long_it_may_last() {
        let ended = the_wait_ended(
            &someone_here(Some(2700), false),
            Duration::from_mins(45),
            true,
        );
        assert_eq!(
            ended,
            "it may wait 2700 s at most while someone is at the machine"
        );
    }

    #[test]
    fn a_wait_past_its_limit_says_how_long_it_may_last() {
        let ended = the_wait_ended(
            &someone_here(Some(2700), true),
            Duration::from_secs(2701),
            false,
        );
        assert_eq!(
            ended,
            "it may wait 2700 s at most while someone is at the machine"
        );
    }

    #[test]
    fn a_wait_its_command_let_go_of_says_its_check_no_longer_holds_it() {
        let ended = the_wait_ended(
            &someone_here(Some(2700), false),
            Duration::from_secs(90),
            true,
        );
        assert_eq!(
            ended,
            "the check that someone is at the machine no longer holds it"
        );
    }

    #[test]
    fn a_wait_is_said_again_when_its_reason_changes_but_not_its_numbers() {
        let here = "someone is at the machine, saying ";
        let pressed = format!("{here}apps are pressed");
        let unsure = format!(
            "{here}it can't tell whether apps are pressed: it ended 69, saying no pressure file"
        );
        assert_ne!(without_its_numbers(&pressed), without_its_numbers(&unsure));
        assert_eq!(
            without_its_numbers("a call is on, saying 3 people"),
            without_its_numbers("a call is on, saying 12 people")
        );
    }

    #[test]
    fn a_wait_runs_as_long_as_its_longest_cap_and_an_hour_at_least() {
        let three_hours = someone_here(Some(3 * 60 * 60), false);
        let short = someone_here(Some(2700), false);
        let uncapped = someone_here(None, false);
        let mut asked_alone = someone_here(Some(5 * 60 * 60), false);
        asked_alone.follower_waits = false;
        assert_eq!(
            waits_at_most(&[short.clone(), three_hours, uncapped.clone()]),
            Duration::from_hours(3),
            "a check allowed three hours was cut off before them"
        );
        assert_eq!(
            waits_at_most(&[short, uncapped]),
            Duration::from_hours(1),
            "checks capped under the hour didn't wait the hour"
        );
        assert_eq!(
            waits_at_most(&[asked_alone]),
            Duration::from_hours(1),
            "a check the follower doesn't wait on set how long it waits"
        );
    }

    /// A check running `script`, refusing every ask but the follower's
    /// own where `follower_waits` is false.
    fn checking(script: &str, why: &str, follower_waits: bool) -> Busy {
        Busy {
            command: vec!["sh".to_owned(), "-c".to_owned(), script.to_owned()],
            why: why.to_owned(),
            follower_waits,
            ..someone_here(None, false)
        }
    }

    #[test]
    fn a_switch_is_clear_only_when_no_check_a_switch_waits_on_holds_it() {
        let system = Path::new("/nix/store/a-system");
        let held = Duration::ZERO;
        let call = checking("exit 0", "a call is on", false);
        let nobody = checking("exit 1", "someone is at the machine", true);
        assert_eq!(
            clear(std::slice::from_ref(&nobody), system, held),
            None,
            "a switch nothing holds wasn't clear"
        );
        assert_eq!(
            clear(&[nobody, call.clone()], system, held),
            Some("a call is on".to_owned()),
            "a check refusing every switch didn't hold it"
        );
        let mut ask_alone = call;
        ask_alone.refuses_the_ask_alone = true;
        assert_eq!(
            clear(&[ask_alone], system, held),
            None,
            "a check refusing only the ask, before anything is fetched, held a switch"
        );
        // Each check is told the system, which isn't here yet.
        let here = checking(
            "[ \"$UPDATE_TO_MAIN_SYSTEM\" = /nix/store/a-system ]",
            "someone is at the machine",
            true,
        );
        assert_eq!(
            clear(std::slice::from_ref(&here), system, held),
            Some("someone is at the machine".to_owned()),
            "a check a switch waits on wasn't told the system"
        );
        // One past the most it may hold a switch holds it no longer.
        let mut capped = here;
        capped.follower_waits_at_most = Some(600);
        assert_eq!(
            clear(
                std::slice::from_ref(&capped),
                system,
                Duration::from_secs(599)
            ),
            Some("someone is at the machine".to_owned()),
            "a check within its most didn't hold the switch"
        );
        assert_eq!(
            clear(&[capped], system, Duration::from_secs(600)),
            None,
            "a check past its most still held the switch"
        );
    }

    #[test]
    fn a_wait_a_person_ended_says_they_asked() {
        let busy = someone_here(None, false);
        let ended = the_wait_ended(&busy, Duration::from_secs(90), false);
        assert_eq!(ended, "a person asked for it");
    }

    #[test]
    fn a_wait_every_ask_keeps_isnt_ended_by_a_person_asking() {
        let busy = someone_here(None, true);
        let ended = the_wait_ended(&busy, Duration::from_secs(90), false);
        assert_eq!(
            ended,
            "the check that someone is at the machine no longer holds it"
        );
    }
}
