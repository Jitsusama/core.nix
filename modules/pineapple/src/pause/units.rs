//! The machine's units a stop pauses: which of the agents' timers run and
//! which units of agents' work there are, and freezing or thawing them so
//! that a unit gone meanwhile counts as done.

use super::Plan;
use super::system::{Runs, unanswered};
use super::words::{both, says, unsequenced};

/// The slice agents' work runs in, and the slice beside it for their
/// timed work. Joel's own terminal's work runs in another, the awaited
/// slice, which is never paused (../slices/jobs-sorter).
const JOBS: &str = "jobs.slice";
const TIMED: &str = "jobs-timed.slice";
/// The prefix of the slices agents' work is sorted into, by quest.
const WORK: &str = "jobs-work";
/// Where agents put a push that waits on its walk slot themselves, which
/// the slices' rules count as agents' too (../slices/agents-ask-first.rules).
const SHARED: &str = "shared.slice";

/// A unit as systemd shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// Its name.
    pub id: String,
    /// The slice it runs in.
    pub slice: String,
    /// Whether it's frozen, thawing, or running.
    pub freezer: String,
    /// Whether it's active.
    pub active: String,
    /// Whether systemd has it loaded, or `not-found` where it knows no
    /// such unit.
    pub load: String,
}

/// The most units a show is asked of once one show of them all has
/// failed. They are then shown in parts of this many, one part after
/// another, each an ask given the runner's whole limit, so a systemd
/// that needs longer than one limit to show them all still shows what
/// it can part by part, and a unit it refuses to show costs only its
/// part. The first part that gets no answer ends the asking, so a
/// systemd that answers nothing costs one limit more than the one show
/// did; one that answers every part costs what it takes to, at most a
/// limit a part, and all of it is spent under the stop's lock.
///
/// A stop's record keeps that the one show got no answer, so the looks
/// of the hour after ask the parts at once and don't wait on it again;
/// the parts are still paid at every look, for each stop that stands,
/// in the daemon's one loop, for as long as the one show fails, and a
/// look freezes nothing until its last part is asked. A look that had
/// to show them in parts says so, though every part was shown.
const PART: usize = 32;

/// Agents' work among the running units systemd showed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// Each unit of agents' work among those shown.
    pub shown: Vec<Shown>,
    /// How they came to be shown in parts, where one show of them all
    /// failed.
    pub parted: Option<Parted>,
}

/// Running units shown in parts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parted {
    /// Why the one show of them all failed.
    pub why: String,
    /// Those systemd wouldn't show in parts either, where it showed
    /// some parts and not all.
    pub unshown: Option<Unshown>,
}

/// The running units systemd named and wouldn't show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unshown {
    /// Why: what one part it wouldn't show came to.
    pub why: String,
    /// Each of them, agents' work or not: those of each part it
    /// wouldn't show, and of each never asked once one got no answer.
    pub units: Vec<String>,
    /// How many units ran, shown or not.
    pub running: usize,
}

/// Why agents' work couldn't be listed, in the words systemd or the run
/// of it gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unlisted {
    /// systemd wouldn't name what runs.
    Names(String),
    /// systemd named what runs and would show none of it.
    Shown(String),
    /// systemd named what runs and gave the one show of it all no
    /// answer, asked just now: what is told, and what that show came to.
    Waited(String, String),
}

impl Unlisted {
    /// Why, as it is told.
    #[must_use]
    pub fn why(&self) -> &str {
        match self {
            Self::Names(why) | Self::Shown(why) | Self::Waited(why, _) => why,
        }
    }

    /// Whether systemd answered at all: one that named what runs did,
    /// whatever came of the show, and one that gave the names no answer
    /// didn't, so it would answer a hold no sooner.
    #[must_use]
    pub fn answered(&self) -> bool {
        match self {
            Self::Names(why) => !unanswered(why),
            Self::Shown(_) | Self::Waited(..) => true,
        }
    }

    /// What the one show of them all came to, where this listing asked
    /// it and it got no answer, so a stop's record can keep that.
    #[must_use]
    pub fn waited(&self) -> Option<&str> {
        match self {
            Self::Waited(_, why) => Some(why),
            Self::Names(_) | Self::Shown(_) => None,
        }
    }
}

/// The plan's timers running now, by name, so a resume starts only those.
///
/// # Errors
///
/// Why systemd couldn't list them.
pub fn active_timers(plan: &Plan, runs: &mut dyn Runs) -> Result<Vec<String>, String> {
    if plan.timers.is_empty() {
        return Ok(Vec::new());
    }
    let args = user(
        &[
            "list-units",
            "--type=timer",
            "--state=active",
            "--plain",
            "--no-legend",
            "--no-pager",
        ],
        &plan.timers,
    );
    runs.run(&plan.systemctl, &args)
        .map(|listed| first_words(&listed))
}

/// Each unit of agents' work running now: every service and scope in the
/// jobs slice itself, in its timed slice, in each slice of the work it
/// sorts by quest, and in the shared slice where pushes wait, but never
/// one the plan keeps, wherever it runs.
///
/// # Errors
///
/// Why systemd couldn't list them, and which ask failed. They are
/// listed in two asks: the names of every running service and scope,
/// agents' or not, and then one show of them all for their slices. A
/// show that got no answer after names that did is told as the show's,
/// since a systemd too slow to show them all isn't one that would
/// answer nothing, and a caller holding a few names again is asking
/// far less of it. Its words don't count the units named, which change
/// from look to look and would each spend a line of the hour's.
///
/// Where that one show fails and more than [`PART`] run, they are
/// shown again in parts. Where some part is shown, that is no failure
/// to list: the work among the parts shown is answered, with the units
/// that weren't and why; and where every part is shown, all of it is,
/// with why the one show failed.
///
/// Where the one show is known to have got no answer of late, and
/// `kept` says what it came to, the parts are asked at once and
/// answered with that. The one show is asked after them only where
/// each part was refused, which cost no wait, and in their place where
/// so few run now that a part would be that show; where a part got no
/// answer and none was shown, it isn't, as it would get none either.
/// Where only some part is shown it isn't asked either, so work among
/// the rest goes unlisted at that look though one show might by now
/// have listed it: that is told, and it is listed at a look that
/// shows its part, or asks the one show.
pub fn agents_work(plan: &Plan, runs: &mut dyn Runs, kept: Option<&str>) -> Result<Work, Unlisted> {
    let listed = user(
        &[
            "list-units",
            "--type=service,scope",
            "--state=running",
            "--plain",
            "--no-legend",
            "--no-pager",
        ],
        &[],
    );
    let units = runs
        .run(&plan.systemctl, &listed)
        .map(|text| first_words(&text))
        .map_err(Unlisted::Names)?;
    if units.is_empty() {
        return Ok(Work::default());
    }
    let unlisted = |why: String| {
        if unanswered(&why) {
            let told = format!("systemd named the running units, and showing them all got {why}");
            return Unlisted::Waited(told, why);
        }
        Unlisted::Shown(why)
    };
    let (all, parted) = match kept.map(|why| (why, in_parts(plan, runs, &units))) {
        Some((why, Ok((all, unshown)))) => {
            let why = why.to_owned();
            (all, Some(Parted { why, unshown }))
        }
        Some((_, Err(Some(why)))) => {
            let told = "systemd named the running units, and showing them in parts got";
            return Err(Unlisted::Shown(format!("{told} {why}")));
        }
        _ => match show(plan, runs, &units) {
            Ok(all) => (all, None),
            Err(why) if kept.is_some() => return Err(unlisted(why)),
            Err(why) => match in_parts(plan, runs, &units) {
                Ok((all, unshown)) => (all, Some(Parted { why, unshown })),
                Err(_) => return Err(unlisted(why)),
            },
        },
    };
    let shown = all
        .into_iter()
        .filter(|unit| {
            [JOBS, TIMED, SHARED].contains(&unit.slice.as_str()) || unit.slice.starts_with(WORK)
        })
        .filter(|unit| !plan.keep.iter().any(|kept| matches(kept, &unit.id)))
        .collect();
    Ok(Work { shown, parted })
}

/// Each of `units` systemd shows when asked them in parts of [`PART`],
/// one part after another, and those it wouldn't with why. A part it
/// gives no answer ends the asking, as it would answer the next no
/// sooner, and the units of every part after it go unshown with its
/// own.
///
/// # Errors
///
/// Where a part would be the show of them all over again, or where no
/// part is shown: with what the part that ended the asking came to,
/// where one got no answer, and nothing where each was refused.
fn in_parts(
    plan: &Plan,
    runs: &mut dyn Runs,
    units: &[String],
) -> Result<(Vec<Shown>, Option<Unshown>), Option<String>> {
    if units.len() <= PART {
        return Err(None);
    }
    let mut all = Vec::new();
    let (mut answered, mut unshown) = (false, None::<Unshown>);
    let mut ended = None;
    let mut parts = units.chunks(PART);
    for part in parts.by_ref() {
        match show(plan, runs, part) {
            Ok(shown) => {
                answered = true;
                all.extend(shown);
            }
            Err(why) => {
                ended = unanswered(&why).then(|| why.clone());
                let left = unshown.get_or_insert(Unshown {
                    why,
                    units: Vec::new(),
                    running: units.len(),
                });
                left.units.extend_from_slice(part);
                if ended.is_some() {
                    break;
                }
            }
        }
    }
    if let Some(left) = unshown.as_mut() {
        left.units.extend(parts.flatten().cloned());
    }
    if answered {
        Ok((all, unshown))
    } else {
        Err(ended)
    }
}

/// Each of `units` as systemd shows it.
///
/// # Errors
///
/// Why systemd couldn't show them.
pub fn show(plan: &Plan, runs: &mut dyn Runs, units: &[String]) -> Result<Vec<Shown>, String> {
    let args = user(
        &[
            "show",
            "--property=Id,Slice,FreezerState,ActiveState,LoadState",
        ],
        units,
    );
    runs.run(&plan.systemctl, &args).map(|text| shown(&text))
}

/// Freezes or thaws `units`, `verb` as systemd says it, and answers
/// those still running that may not be as asked, with why: what
/// systemctl said of the first of them it named, as [`of_one`] picks
/// the line, since what it said first may be of another; what it said
/// first where no line that says something names one of those asked;
/// and where one names only others, that it said why of other work
/// only and doesn't show this as asked.
/// One that ended meanwhile is as good as frozen or thawed, so it isn't
/// a failure; only one systemd shows as `inactive` or `failed` has
/// ended, so one it shows reloading or stopping still runs, and so
/// does one it says nothing of.
///
/// After a freeze, systemd saying a unit is frozen isn't enough: it goes
/// on saying so of work the jobs sorter thawed, whose freeze it may just
/// have refused. The systemctl read and tried here, 262, freezes and
/// thaws name by name, goes on past each it couldn't and says it by
/// name, so such a unit is passed over only where what systemctl said
/// names another and not it, by its whole name, so that one whose name
/// ends another's isn't read as named with it; where it names none,
/// nothing says which froze. Where systemd gave no answer, or won't
/// show the units, it isn't known which are left, so every one is, and
/// why says that it wouldn't show them where it wouldn't; one that gave
/// no answer isn't asked to show them, as it would answer that no
/// sooner.
pub fn settle(
    plan: &Plan,
    runs: &mut dyn Runs,
    verb: &str,
    units: &[String],
) -> Option<(Vec<String>, String)> {
    if units.is_empty() {
        return None;
    }
    let why = runs.run(&plan.systemctl, &user(&[verb], units)).err()?;
    if unanswered(&why) {
        return Some((units.to_vec(), why));
    }
    let now = match show(plan, runs, units) {
        Ok(now) => now,
        Err(unshown) => return Some((units.to_vec(), unshown_too(&why, &unshown))),
    };
    let freezes = verb == "freeze";
    let unnamed = !any_of(&why, units);
    let left = |unit: &&String| {
        let Some(shown) = now.iter().find(|shown| shown.id == **unit) else {
            return true;
        };
        if ["inactive", "failed"].contains(&shown.active.as_str()) {
            return false;
        }
        if freezes {
            shown.freezer != "frozen" || unnamed || says_of(&why, unit)
        } else {
            shown.freezer != "running"
        }
    };
    let left: Vec<String> = units.iter().filter(left).cloned().collect();
    if left.is_empty() {
        return None;
    }
    let others = why.lines().any(|line| says(line) && any_of(line, units));
    let said = match of_one(&why, &left, units) {
        Some(line) => line.to_owned(),
        None if others => {
            let asked = if freezes { "frozen" } else { "thawed" };
            format!("systemd said why of other work only, and doesn't show this {asked}")
        }
        None => first(&why).to_owned(),
    };
    Some((left, said))
}

/// The line of what systemctl said, `why`, to tell of the units `left`
/// among those `asked`: the first that names one of them, as
/// [`says_of`] reads a name, and says something once made plain. A
/// line naming one that says nothing then, as a title alone does, is
/// passed over for it. Where only such lines name one, the first line
/// that says something and names none of those asked is told, so that
/// another's cause isn't told of these; where there is none, a line of
/// nothing, which is told as a failure with no cause. None where no
/// line names one of those left.
fn of_one<'a>(why: &'a str, left: &[String], asked: &[String]) -> Option<&'a str> {
    let names = |line: &&str| any_of(line, left);
    let free = |line: &&str| says(line) && !any_of(line, asked);
    let told = why.lines().find(|line| names(line) && says(line));
    told.or_else(|| {
        why.lines().find(names)?;
        Some(why.lines().map(str::trim).find(free).unwrap_or_default())
    })
}

/// Whether `said` names one of `units`, as [`says_of`] reads a name.
fn any_of(said: &str, units: &[String]) -> bool {
    units.iter().any(|unit| says_of(said, unit))
}

/// Whether what systemctl said, `why`, names `unit`: whole, with
/// nothing a unit's name may hold before it or after it, so not as the
/// start or the end of a longer name. The colon systemctl 262 sets
/// after a name it couldn't freeze, or a full stop that ends what it
/// said, may follow it, though a name may hold either, where no more
/// of a name follows that.
///
/// It is read as it stands and again without its terminal sequences,
/// as [`unsequenced`] takes them out, and names the unit where either
/// reading does. Without them, a name set in colour isn't read as the
/// end of a longer one for the letter its colour ends on. As it stands,
/// taking a sequence out never un-names a unit: one read as unnamed
/// beside one that is named is passed over, which costs more than one
/// told that needn't have been. So a unit named only where no terminal
/// draws it, as in a link's address, reads as named, as it did before
/// sequences were taken out.
fn says_of(why: &str, unit: &str) -> bool {
    names_in(why, unit) || names_in(&unsequenced(why), unit)
}

/// Whether `why`, read as it is given, names `unit` as [`says_of`]
/// says a unit is named.
fn names_in(why: &str, unit: &str) -> bool {
    let names = |character: char| {
        character.is_ascii_alphanumeric() || [':', '-', '_', '.', '\\', '@'].contains(&character)
    };
    !unit.is_empty()
        && why.match_indices(unit).any(|(at, _)| {
            let before = why[..at].chars().next_back();
            let mut after = why[at + unit.len()..].chars();
            let ends = match after.next() {
                None => true,
                Some('.' | ':') => !after.next().is_some_and(names),
                Some(next) => !names(next),
            };
            ends && !before.is_some_and(names)
        })
}

/// Why systemd refused, `why`, and that it then wouldn't show which
/// are left, for `unshown`: the [`first`] line of each, cut on its own
/// as [`both`] joins them, so a long refusal leaves the rest told.
fn unshown_too(why: &str, unshown: &str) -> String {
    let joiner = ", and systemd wouldn't show which are left: ";
    both(first(why), joiner, first(unshown))
}

/// The first line of what a run said that says something, as
/// [`says`] has it, so a line of nothing drawn ahead of the cause
/// isn't told in its place.
fn first(said: &str) -> &str {
    said.lines()
        .map(str::trim)
        .find(|line| says(line))
        .unwrap_or_default()
}

/// Stops `timers`, and answers those still running with why where
/// systemd refused. One that is no longer running, as one whose unit a
/// switch took away, is as good as stopped, so it isn't a failure; but
/// the systemd read here, 262, stops several as one job, which a name
/// it no longer knows fails for them all, so those still running are
/// asked stopped once more without it, and why is what that came to.
/// Where systemd won't say which run, every one is, and why says that
/// it wouldn't show them too; where it gave the stop no answer and so
/// isn't asked, every one is, and so is one it says nothing of.
pub fn stop(plan: &Plan, runs: &mut dyn Runs, timers: &[String]) -> Option<(Vec<String>, String)> {
    let why = runs.run(&plan.systemctl, &user(&["stop"], timers)).err()?;
    if unanswered(&why) {
        return Some((timers.to_vec(), why));
    }
    let now = match show(plan, runs, timers) {
        Ok(now) => now,
        Err(unshown) => return Some((timers.to_vec(), unshown_too(&why, &unshown))),
    };
    let stopped = |timer: &&String| {
        let shown = now.iter().find(|unit| unit.id == **timer);
        shown.is_some_and(|unit| unit.active != "active")
    };
    let running: Vec<String> = timers.iter().filter(|one| !stopped(one)).cloned().collect();
    if running.is_empty() {
        return None;
    }
    if running.len() == timers.len() {
        return Some((running, why));
    }
    let why = runs
        .run(&plan.systemctl, &user(&["stop"], &running))
        .err()?;
    Some((running, why))
}

/// Starts `timers`, and answers those left to start with why where
/// systemd refused. systemd starts several as one job, as it stops them,
/// which one it can't start fails for them all. One whose unit a switch
/// took away has nothing left to start, so it isn't a failure, and nor
/// is one that runs already; one systemd knows but hasn't loaded, as one
/// masked since, is left, and why is what systemd says its unit is,
/// since what the start said may be of another. The rest are asked
/// started once more without any of those, and where that fails they
/// are all left and why is what it came to, and what systemd says each
/// unit it hasn't loaded is. A timer systemd says nothing of is asked
/// with the rest and left where they are; where it won't say of any,
/// every one is, and why says that it wouldn't show them too; and where
/// it gave the start no answer and so isn't asked, every one is. What
/// systemd shows is taken as it stands at that one look, so a timer it
/// shows gone then isn't asked after again.
///
/// A timer that stays masked so keeps its resume unfinished, asked each
/// minute and told as any failure that lasts, until it is unmasked. A
/// switch that takes its unit away ends that only where systemd then
/// shows it as not found, which a mask standing apart from the unit
/// may keep it from. That is chosen over letting it go: a resume that
/// read as whole would leave a timer the stop stopped stopped with
/// nothing saying so.
pub fn start(plan: &Plan, runs: &mut dyn Runs, timers: &[String]) -> Option<(Vec<String>, String)> {
    if timers.is_empty() {
        return None;
    }
    let why = runs.run(&plan.systemctl, &user(&["start"], timers)).err()?;
    if unanswered(&why) {
        return Some((timers.to_vec(), why));
    }
    let now = match show(plan, runs, timers) {
        Ok(now) => now,
        Err(unshown) => return Some((timers.to_vec(), unshown_too(&why, &unshown))),
    };
    let said = |timer: &String| now.iter().find(|unit| unit.id == *timer);
    let done = |timer: &String| {
        said(timer).is_some_and(|unit| unit.load == "not-found" || unit.active == "active")
    };
    let left: Vec<String> = timers.iter().filter(|one| !done(one)).cloned().collect();
    let (unable, able): (Vec<String>, Vec<String>) = left
        .iter()
        .cloned()
        .partition(|one| said(one).is_some_and(|unit| unit.load != "loaded"));
    if able.len() == timers.len() {
        return Some((left, why));
    }
    let started = if able.is_empty() {
        Ok(String::new())
    } else {
        runs.run(&plan.systemctl, &user(&["start"], &able))
    };
    let states: Vec<String> = unable
        .iter()
        .filter_map(said)
        .map(|unit| format!("{} is {}", unit.id, unit.load))
        .collect();
    match started {
        Ok(_) if unable.is_empty() => None,
        Ok(_) => Some((unable, states.join(", "))),
        Err(why) if unable.is_empty() => Some((left, why)),
        Err(why) => Some((left, both(first(&why), ", and ", &states.join(", ")))),
    }
}

/// Whether `name` is `pattern`, where each `*` stands for any run of
/// characters.
pub fn matches(pattern: &str, name: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or_default();
    let Some(mut rest) = name.strip_prefix(first) else {
        return false;
    };
    let parts: Vec<&str> = parts.collect();
    let Some((last, middle)) = parts.split_last() else {
        return rest.is_empty();
    };
    for part in middle {
        let Some(at) = rest.find(part) else {
            return false;
        };
        rest = &rest[at + part.len()..];
    }
    rest.ends_with(last)
}

/// Each unit `systemctl show` describes, from its blocks of lines parted
/// by a blank one, read in whatever order systemd says their keys: the
/// systemd here says `Id=` first, which nothing promises.
fn shown(text: &str) -> Vec<Shown> {
    text.split("\n\n")
        .filter_map(|block| {
            let mut unit = Shown::default();
            for line in block.lines() {
                let Some((key, value)) = line.split_once('=') else {
                    continue;
                };
                let field = match key {
                    "Id" => &mut unit.id,
                    "Slice" => &mut unit.slice,
                    "FreezerState" => &mut unit.freezer,
                    "ActiveState" => &mut unit.active,
                    "LoadState" => &mut unit.load,
                    _ => continue,
                };
                value.clone_into(field);
            }
            (!unit.id.is_empty()).then_some(unit)
        })
        .collect()
}

fn first_words(listed: &str) -> Vec<String> {
    listed
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .map(str::to_owned)
        .collect()
}

/// systemctl's words for the user's own manager: `act`, then `names`
/// after the word that ends its options, so a unit whose name starts
/// with a dash is read as a name. A running unit named so otherwise
/// failed the showing of every unit, and with it each freeze.
pub fn user(act: &[&str], names: &[String]) -> Vec<String> {
    let mut args = vec!["--user".to_owned()];
    args.extend(act.iter().map(|word| (*word).to_owned()));
    if !names.is_empty() {
        args.push("--".to_owned());
        args.extend(names.iter().cloned());
    }
    args
}

#[cfg(test)]
mod tests {
    use super::{of_one, says_of, user};

    #[test]
    fn a_unit_is_named_only_whole_whatever_is_set_around_its_name() {
        for (said, named) in [
            (
                "Failed to freeze unit a.scope: Device or resource busy",
                true,
            ),
            ("Unit a.scope not found.", true),
            ("Failed to add reference to unit a.scope.", true),
            ("a.scope", true),
            ("Failed to freeze 'a.scope'", true),
            ("Failed to freeze (a.scope), b.scope", true),
            ("Failed to freeze b.scope, a.scope, c.scope", true),
            (
                "Failed to freeze unit x-a.scope: busy\nFailed to freeze unit a.scope: busy",
                true,
            ),
            ("Failed to freeze x-a.scope, a.scope", true),
            (
                "Failed to freeze unit \u{1b}[1ma.scope\u{1b}[0m: busy",
                true,
            ),
            ("Failed to freeze unit a.scope:\u{1b}[0mbusy", true),
            // Only the reading without sequences names this one, and
            // only while a title left open stops at its line's end.
            (
                "Failed to freeze unit b.scope\u{1b}]0;\n\
                 busy\u{7}\u{1b}[1ma.scope\u{1b}[0m: busy",
                true,
            ),
            // Both are drawn as one longer name. The first is named as
            // it stands, where a mark ends the sequence, which is the
            // telling too much that is taken; the second is named by
            // neither reading, and would be were a sequence taken out
            // to leave a blank.
            ("Failed to freeze unit b\u{1b}[2~a.scope: busy", true),
            ("\u{1b}[0;1;31mFailed to freeze b\u{1b}[0ma.scope", false),
            (
                "\u{1b}]8;;file:///run/a.scope\u{7}b.scope\u{1b}]8;;\u{7}",
                true,
            ),
            (
                "Failed to freeze unit x-a.scope: Device or resource busy",
                false,
            ),
            (
                "Failed to freeze unit a.scope.d: Device or resource busy",
                false,
            ),
            (
                "Failed to freeze unit a.scope:b: Device or resource busy",
                false,
            ),
            ("Failed to freeze unit b@a.scope", false),
            ("Failed to freeze unit x_a.scope", false),
            ("Failed to freeze unit b:a.scope", false),
            ("Failed to freeze unit b.a.scope", false),
            ("Failed to freeze unit b\\a.scope", false),
            ("Failed to freeze unit a.scope..", false),
            ("Failed to freeze unit a.scope::", false),
            ("Failed to freeze unit a.scopes", false),
            ("Failed to freeze unit b.scope", false),
        ] {
            assert_eq!(
                says_of(said, "a.scope"),
                named,
                "a unit is named where its whole name stands with nothing of a name \
                 around it, a colon or a full stop that ends it apart, read as it \
                 stands or without its terminal sequences: {said}"
            );
        }
        assert!(
            !says_of("Failed to freeze a.scope, b.scope", ""),
            "and a unit with no name is named by nothing, though nothing of a name \
             stands either side of a comma's blank"
        );
    }

    #[test]
    fn the_line_told_of_a_unit_is_the_first_that_names_it_and_says_something() {
        let busy = "Failed to freeze unit a.scope: Device or resource busy";
        let joined = "Failed to freeze unit a.scope:\u{1b}[0mDevice or resource busy";
        let coloured = "Failed to freeze unit \u{1b}[1ma.scope\u{1b}[0m: busy";
        let linked = "\u{1b}]8;;file:///run/a.scope\u{7}see the unit\u{1b}]8;;\u{7}";
        let title = "\u{1b}]0;freeze a.scope\u{7}";
        let unnamed = "Failed to freeze: Connection timed out";
        let other = "Failed to freeze unit b.scope: busy";
        let rows = [
            (
                format!("{busy}\nSee \"systemctl status a.scope\" for details."),
                Some(busy),
                "of two lines that name it and say something, the first is told",
            ),
            (
                format!("{title}\n{busy}"),
                Some(busy),
                "a line naming it in a title alone says nothing once plain, and is passed over",
            ),
            (
                format!("{joined}\nSee \"systemctl status a.scope\" for details."),
                Some(joined),
                "a line naming it only as it stands that says why is told ahead of a later one",
            ),
            (
                format!("warning: b.scope\n{coloured}"),
                Some(coloured),
                "a line naming it in colour is found",
            ),
            (
                format!("\u{1b}[0m\n{linked}"),
                Some(linked),
                "one naming it in a link's address alone is told for what it draws",
            ),
            (
                format!("\u{1b}[0m\n  {unnamed}\n{title}\nlater"),
                Some(unnamed),
                "where only a line that says nothing names it, the first line that says \
                 something and names none of the work asked is told, though it stands \
                 ahead of that line",
            ),
            (
                format!("{other}\n{title}\n{unnamed}"),
                Some(unnamed),
                "a line of other work that was asked is passed over there, not told of this",
            ),
            (
                format!("{}\n{title}\n{unnamed}", coloured.replace("a.s", "b.s")),
                Some(unnamed),
                "as is one naming that work in colour",
            ),
            (
                format!("{other}\n{title}"),
                Some(""),
                "where each line that says a thing names work asked, a line of nothing is told",
            ),
            (
                other.to_owned(),
                None,
                "where no line names it, none is told of it",
            ),
        ];
        let asked = ["a.scope", "b.scope"].map(str::to_owned);
        for (why, line, holds) in rows {
            assert_eq!(of_one(&why, &asked[..1], &asked), line, "{holds}");
        }
    }

    #[test]
    fn unit_names_follow_the_word_that_ends_systemctls_options() {
        let names = ["-x.service".to_owned(), "work-1-2.scope".to_owned()];
        assert_eq!(
            user(&["freeze"], &names),
            ["--user", "freeze", "--", "-x.service", "work-1-2.scope"],
            "a unit named like an option is read as a name, as systemd 262 says to: \
             without the word it answers `invalid option`"
        );
        assert_eq!(
            user(&["list-units", "--no-pager"], &[]),
            ["--user", "list-units", "--no-pager"],
            "and with no names nothing ends the options"
        );
    }
}
