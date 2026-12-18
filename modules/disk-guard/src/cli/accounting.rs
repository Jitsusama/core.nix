//! What `disk-guard account` says: a disk's own lines, which sum to its
//! size, and what holds the data it stores, class by class, with what no
//! class has counted said beside them.

use super::{Env, failed};
use crate::accounting::{Account, Class};
use crate::counting::stalls::{BothRests, RestsFor};
use crate::swap::Peaks;
use crate::units::{float, shown as size};
use serde_json::{Value, json};
use std::io::Write;
use std::path::Path;
use terminal_kit::layout::{self, Align};
use terminal_kit::{Context, Exit, Failure, Help};

/// The disk's own lines, each with its share of the disk.
const LINES: [(&str, Align); 3] = [
    ("THE DISK", Align::Left),
    ("SIZE", Align::Right),
    ("SHARE", Align::Right),
];

/// The classes: what only each holds, what it shares, and where it is.
const CLASSES: [(&str, Align); 4] = [
    ("HOLDS THE DATA", Align::Left),
    ("OWN", Align::Right),
    ("SHARED", Align::Right),
    ("WHERE", Align::Left),
];

/// What no class has counted, as the classes' last line names it, and
/// what more than one class holds, counted once, as the line before it.
const UNCOUNTED: &str = "not yet counted";
const BETWEEN: &str = "shared between classes";

/// The largest things in the classes that count each of theirs apart.
const ITEMS: [(&str, Align); 3] = [
    ("THE LARGEST IN EACH", Align::Left),
    ("OWN", Align::Right),
    ("SHARED", Align::Right),
];

/// How many of a class's things the account lists; its JSON holds all.
const LISTED: usize = 5;

/// `account`'s help.
pub(super) fn help() -> Help {
    Help::new("account", "where a disk's bytes are, by its own count")
        .example("disk-guard account", "the disk / is on")
        .example("disk-guard account ~ --json", "as disk-guard.account/2")
        .example("sudo disk-guard account --count", "count its classes now")
        .argument("[path]", "anything on the disk to account for")
        .option("--count", "count the classes afresh first, which root can")
        .exit(Exit::NotFound, "the path isn't there")
        .exit(
            Exit::Refused,
            "--count was asked by an account that isn't root",
        )
        .exit(
            Exit::TryAgain,
            "a count of the disk is under way, a balance is moving it, or the count \
             was told to end before it had read the disk",
        )
}

/// A share of a whole, to a tenth of a percent.
fn share(part: u64, whole: u64) -> String {
    if whole == 0 {
        return "-".to_owned();
    }
    format!("{:.1}%", float(part) / float(whole) * 100.0)
}

/// Since when the account's guard owes a measure of what holds the
/// disks for a disk short of room, in wall seconds, in one read of
/// its memory: none where it owes one for a clear by hand alone, as
/// its own status has it. It's `answer`'s own figure, and for seeing that it moved, as
/// `used_at_a_glance` is for a disk: the guard saves its memory every
/// five minutes whatever changed in it, so the file moving says
/// nothing, and it is none of `kept_files`.
///
/// The one figure is taken and nothing else is read as the guard's
/// own type: the command and the guard are different builds for the
/// length of a switch, and a field this build can't read would say a
/// guard that owes a measure owes none.
#[must_use]
pub fn owed_at_a_glance(env: &Env) -> Option<f64> {
    // A memory that isn't there or won't read is a guard that owes
    // nothing it can say, as one that never ran is.
    let memory = std::fs::read(env.state.join(crate::state::MEMORY)).ok()?;
    let memory: Value = serde_json::from_slice(&memory).ok()?;
    // One owed for a clear alone is no debt to say, as the guard's
    // own status has it: its folder's mark says it.
    let owed = &memory["holders_owed"];
    let for_clear = owed["for_clear"].as_bool().unwrap_or(false);
    owed["since"].as_f64().filter(|_| !for_clear)
}

/// Each day's most swap, as the answer's `swap_peaks` holds them.
fn peaks_said(peaks: &Peaks) -> Vec<Value> {
    peaks
        .iter()
        .map(|(day, peak)| {
            json!({
                "day": day, "used_bytes": peak.used, "on_disk_bytes": peak.on_disk,
                "programs_bytes": peak.programs,
            })
        })
        .collect()
}

/// The most swap in use and the most written to the disk over the days
/// kept, each with its day, or nothing where no day is kept; and the most
/// of programs' memory, which a hibernation must hold, where a day kept
/// says, with how many do where not every day does.
fn peaks_in_words(peaks: &Peaks) -> Option<String> {
    let (used_on, used) = peaks.iter().max_by_key(|(_, peak)| peak.used)?;
    let (disk_on, disk) = peaks.iter().max_by_key(|(_, peak)| peak.on_disk)?;
    let over = match peaks.len() {
        1 => "On the one day kept".to_owned(),
        days => format!("Over the {days} days kept"),
    };
    let said: Vec<_> = peaks
        .iter()
        .filter_map(|(day, peak)| Some((peak.programs?, day)))
        .collect();
    let held = said.iter().max().map_or_else(String::new, |(most, on)| {
        // A day kept before it was read says none, and a most over a few
        // days isn't evidence of all of them.
        let by = match said.len() {
            all if all == peaks.len() => String::new(),
            1 => ", by the one of those days that holds it".to_owned(),
            some => format!(", by the {some} of those days that hold it"),
        };
        format!(
            " Programs' memory at one moment, in memory and swapped, was at its most {} \
             ({on}){by}. A hibernation has the swap file hold that, and its image's other \
             pages beside: up to two fifths of the machine's memory, more only where the \
             kernel can't free it.",
            size(*most)
        )
    });
    Some(format!(
        "{over}, the most swap in use was {} ({used_on}) and the most written to the \
         disk was {} ({disk_on}).{held}",
        size(used.used),
        size(disk.on_disk),
    ))
}

/// What a count of the disk `path` is on, asked by hand, says of the
/// `error` it ended with. A count already under way is told by what
/// the count says and not by the kind of error, which a call beneath a
/// real count gives too, as where a file's lease refuses its open: that
/// one is a count that failed, as the guard's own by night says it.
#[must_use]
pub fn uncounted(error: &std::io::Error, path: &Path) -> Failure {
    use crate::counting::said::Answer;
    match crate::counting::said::answer(error) {
        Some(Answer::UnderWay) => return Failure::new(Exit::TryAgain, error.to_string()),
        Some(Answer::AnotherKind | Answer::NoRoot) | None => {}
    }
    match error.kind() {
        std::io::ErrorKind::ResourceBusy => Failure::new(
            Exit::TryAgain,
            "this disk can't be counted until it's left still",
        )
        .because(error.to_string()),
        std::io::ErrorKind::NotFound => {
            Failure::new(Exit::NotFound, format!("{} isn't there", path.display()))
        }
        _ => Failure::new(Exit::Failed, "the disk couldn't be counted").because(error.to_string()),
    }
}

/// Why a count is root's alone to ask: on Linux a disk's trees are
/// root's to read, and on a Mac what is counted is kept where only the
/// machine's guard writes.
#[cfg(target_os = "linux")]
const ROOTS: &str = "only root can read a disk's trees to count them";
#[cfg(target_os = "macos")]
const ROOTS: &str = "only root keeps a count where the machine's guard keeps its own";

/// What a count told to end says as it ends: a walk that kept what
/// it had read, and a count of a disk's trees, which keeps nothing.
const KEPT_A_PART: &str = "the count was told to end before it had read all of the disk: \
                           what it had read is kept as a part, beside the count kept before";
const KEPT_NOTHING: &str = "the count was told to end before it had read all of the disk: \
                            nothing of it is kept, and the count kept before stands";

/// How often at most a count asks whether it was told to end: it is
/// asked at every item a count of a disk's trees reads, and the
/// answer costs a call into the kernel.
const ASKS_EVERY: std::time::Duration = std::time::Duration::from_millis(50);

/// Counts the classes of the disk `path` is on, as the machine's guard
/// does by night, and keeps what it found where that guard does. Told
/// to end meanwhile (SIGTERM, as a unit's manager sends one at the end
/// of the time the unit is given), a walk keeps what it had read as a
/// part, beside the count kept before, and the command fails saying
/// so, as one to ask again; the signal is held from here on, so
/// nothing ends the command before it has kept that.
pub(super) fn count(env: &Env, path: &Path) -> Result<(), Failure> {
    // SAFETY: geteuid only reads the process's own credentials.
    if unsafe { libc::geteuid() } != 0 {
        return Err(Failure::new(Exit::Refused, ROOTS).try_this("sudo disk-guard account --count"));
    }
    let config = super::read_config(&env.system_config)?;
    crate::commands::hold_end().map_err(failed)?;
    let counted = counted(env, &config.account, path);
    let counted = counted.map_err(|error| uncounted(&error, path))?;
    let Some(counted) = counted else {
        // Only its end stops a count by hand.
        return Err(Failure::new(Exit::TryAgain, KEPT_NOTHING));
    };
    let part = counted.ended;
    crate::accounting::keep(&env.system_state, counted).map_err(failed)?;
    if part {
        return Err(Failure::new(Exit::TryAgain, KEPT_A_PART));
    }
    Ok(())
}

/// A Btrfs disk counted by its trees, and a disk of another kind, which
/// keeps none a count could read, as a Mac's keeps none, by a walk of
/// each class's roots: as the guard of a machine that asks for a walk
/// counts either by night, and resting as that count does while a
/// file the machine names is held locked (`crate::counting::rests`).
fn counted(
    env: &Env,
    account: &crate::config::Counting,
    path: &Path,
) -> std::io::Result<Option<crate::accounting::Counted>> {
    // A machine that swaps to no file, or keeps no list of them as a
    // Mac keeps none, has none to place.
    let listed = std::fs::read_to_string(env.processes.join("swaps")).unwrap_or_default();
    let swaps: Vec<_> = crate::accounting::swap_files(&listed)
        .into_iter()
        .map(|swap| swap.path)
        .collect();
    let real = resolved(path)?;
    let listing = env.processes.join("locks");
    let says = |line: &str| say!("{line}");
    let named = RestsFor::of(account);
    let rests = BothRests::through(&named, &listing, &says);
    // A count told to end rests no longer and is not stopped, which
    // would keep nothing: its walk is refused what it has yet to read.
    let told = std::cell::Cell::new(false);
    let asked = std::cell::Cell::new(std::time::Instant::now());
    let ended = || {
        if !told.get() && asked.get().elapsed() >= ASKS_EVERY {
            asked.set(std::time::Instant::now());
            told.set(crate::commands::end_waiting());
        }
        told.get()
    };
    let stop = || {
        let _ = rests.stops(&ended);
        false
    };
    let asks: (&dyn Fn() -> bool, &dyn Fn() -> bool) = (&stop, &ended);
    crate::counting::of_any_kind_until(&real, &account.classes, &swaps, &env.system_state, asks)
}

/// The path a count was asked of as root named it, whatever links lie
/// on the way, and whole, since a walk's count keeps the path to be
/// found again from anywhere: the count itself takes no path that
/// passes through a link, since by night whoever owns a folder on the
/// way to a root could aim it anywhere. Resolving a path asks after
/// each folder on the way by name, so the path as typed is first
/// refused where it lies on a mount served from elsewhere, and on a
/// Mac nothing is fetched for this thread from here on, as its count
/// has it. Refused as spelled: one typed through a link that leads
/// into such a mount is followed there, and waits with it.
fn resolved(path: &Path) -> std::io::Result<std::path::PathBuf> {
    #[cfg(target_os = "macos")]
    crate::macos::fetching::never()?;
    crate::pool::unserved(&std::path::absolute(path)?)?;
    std::fs::canonicalize(path)
}

/// A class's row: its name, what only it holds, what it shares and
/// where it is.
fn class_said(class: &Class) -> Vec<String> {
    let roots: Vec<String> = class
        .roots
        .iter()
        .map(|root| root.display().to_string())
        .collect();
    vec![
        class.name.clone(),
        size(class.own),
        size(class.shared),
        roots.join(layout::ITEMS),
    ]
}

/// The largest things of each class that counts its own apart, each
/// named with its class, and how many more a class holds than are
/// listed.
fn items_said(classes: &[Class]) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for class in classes {
        for item in class.items.iter().take(LISTED) {
            let name = format!("{}: {}", class.name, item.name);
            rows.push(vec![name, size(item.own), size(item.shared)]);
        }
        let more = class.items.len().saturating_sub(LISTED);
        if more > 0 {
            let rest: u64 = class.items.iter().skip(LISTED).map(|item| item.own).sum();
            let name = format!("{}: {more} more", class.name);
            rows.push(vec![name, size(rest), String::new()]);
        }
    }
    rows
}

/// When the classes were counted, in words, with what that count said
/// of the declaration, or how they come to be where the disk is one the
/// machine's guard can count and hasn't.
fn counted_said(account: &Account) -> Vec<String> {
    let Some(at) = account.counted_at else {
        let uncounted = "The machine's guard hasn't counted this disk's classes: it counts a \
                         Btrfs disk by night once its machine declares classes, and root can \
                         ask with --count.";
        // A count set aside is said in the place of one made.
        let aside = account.notes.iter().map(|note| format!("{note}."));
        return account
            .pool
            .iter()
            .map(|_| uncounted.to_owned())
            .chain(aside)
            .collect();
    };
    // A wall clock's seconds fit; one that doesn't names no time.
    let at = i64::try_from(crate::units::whole(at)).unwrap_or(i64::MAX);
    let when = format!(
        "The classes are as the machine's guard counted them at {}; what the disk stores \
         is as it is now.",
        terminal_kit::time::rfc3339(at),
    );
    // Said only where there is any: a disk of fresh files keeps none.
    let unread = account.unread.filter(|unread| *unread > 0).map(|unread| {
        format!(
            "Of what is stored, {} is kept and read by nothing: a run of the disk stays \
             whole while any part of it is read, so a file rewritten in part keeps what it \
             no longer reads. A run is given back once nothing reads any of it: the file \
             written anew, and each snapshot or copy that reads the run gone. With --json \
             each class and thing says its share as kept_unread_bytes.",
            size(unread),
        )
    });
    let notes = account.notes.iter();
    std::iter::once(when)
        .chain(unread)
        .chain(notes.map(|note| format!("The count says: {note}.")))
        .collect()
}

/// What each swap file on the disk holds now, of what it may.
fn swapping(account: &Account) -> Vec<String> {
    let said = |swap: &crate::accounting::Swap| {
        format!(
            "{} holds {} of swapped memory now, of the {} it may.",
            swap.path.display(),
            size(swap.used),
            size(swap.bytes)
        )
    };
    account.swap.iter().map(said).collect()
}

/// What the guards kept that an account says beside a disk, the same
/// whichever disk is asked about, so a reader of several disks reads
/// it once: `ends` reads the README of each quest the account's config
/// names a folder of, and the disk-account daemon answers every disk
/// it serves in one read.
pub struct Beside {
    /// What the account's guard kept of swap's most each day, if it runs.
    peaks: Peaks,
    /// What the machine's guard kept of its disks' writes each day: the
    /// machine's, whichever disk was asked about.
    written: crate::written::Written,
    /// What the machine's guard kept of what keeps the store, if it
    /// read it.
    store: Option<crate::store_kept::Kept>,
    /// What says whether an owner of the store's roots has ended: the
    /// quests this account's guard reads, and who holds its trees.
    ends: super::store::Ends,
    /// When the account's guard began its last measure of what holds
    /// the disks that ended whole, if one has: how old the sizes its
    /// status says are.
    measured: Option<f64>,
    /// Since when the account's guard owes a measure of what holds the
    /// disks, if it does: a disk below healthy, or past its budget,
    /// since the last that ended whole.
    owed: Option<f64>,
    /// The word of a night's balance that left a disk short of room in
    /// no chunk, where the machine's config names one: said by the
    /// account of the disk it is of, and by no other's.
    short: Option<super::short::Short>,
}

impl Beside {
    /// What the guards under `env` kept, as it is now.
    #[must_use]
    pub fn of(env: &Env) -> Beside {
        let store = crate::store_kept::load(&env.system_state);
        Beside {
            peaks: crate::swap::load(&env.state),
            written: crate::written::load(&env.system_state),
            ends: super::store::Ends::of(env, store.as_ref()),
            store,
            // A ledger that isn't there or won't read is a guard that
            // measured nothing, as the guard itself takes it.
            measured: crate::ledger::load(&env.state).last().map(|last| last.at),
            owed: owed_at_a_glance(env),
            short: super::short::Short::of(env),
        }
    }
}

/// The disk `path` is on as it is now, read for an account.
fn disk(env: &Env, path: &Path) -> std::io::Result<Account> {
    Account::read(path, &env.processes.join("swaps"), &env.system_state)
}

/// `account` with `beside` as `disk-guard.account/2`.
fn json(env: &Env, account: &Account, beside: &Beside) -> Value {
    let mut answer = account.json();
    answer["swap_peaks"] = peaks_said(&beside.peaks).into();
    answer["written"] = super::written::json(&beside.written).into();
    // None kept is said as null, as one that won't be said is.
    answer["store"] = serde_json::to_value(&beside.store).unwrap_or_default();
    if let Some(kept) = &beside.store {
        super::store::say_ended(&mut answer["store"], kept, &beside.ends);
    }
    answer["quests_unread_long"] = beside.ends.long_unread();
    answer["holders_measured_at"] = beside.measured.into();
    answer["holders_owed_since"] = beside.owed.into();
    answer["chunks_short"] = super::short::json(beside.short.as_ref(), &account.path);
    super::budgets::json(env, account, &mut answer);
    answer
}

/// The account of the disk `path` is on as `disk-guard.account/2`, what
/// `account --json` answers, by this. Whoever holds it ready for
/// several disks, as the disk-account daemon does
/// (../../../disk-account), answers by `answer_beside`, which says a
/// disk by the same `json`, so the two never say one differently. That
/// daemon's records tell no path and no folder's name, by a table of
/// the fields named here: one added is named in
/// `tests/guard/account_fields.txt` too, or no record tells it.
///
/// # Errors
///
/// When the path isn't there, or its disk won't say its size.
pub fn answer(env: &Env, path: &Path) -> std::io::Result<Value> {
    // The disk first, as `answer_beside` reads it: a path that isn't
    // there is refused before any file the guards kept is opened.
    Ok(json(env, &disk(env, path)?, &Beside::of(env)))
}

/// `answer`, with what the guards kept asked of `beside`, so a reader
/// of several disks reads that once: the disk at `path` is read now,
/// and `beside` says what it said when it was read. It is asked only
/// once the disk has read, as `answer` reads, so a reader that keeps
/// it from its first asking opens no kept file for a disk that won't.
///
/// # Errors
///
/// As `answer`.
pub fn answer_beside<'kept>(
    env: &Env,
    path: &Path,
    beside: &dyn Fn() -> &'kept Beside,
) -> std::io::Result<Value> {
    let account = disk(env, path)?;
    Ok(json(env, &account, beside()))
}

/// What the disk `path` is on holds by the kernel's own count, in one
/// call that reads no Btrfs chunk: its blocks less those free to an
/// account. It's for seeing that a disk moved, not for saying how full
/// it is, which `answer` does.
///
/// # Errors
///
/// When the path isn't there, or its disk won't say.
pub fn used_at_a_glance(path: &Path) -> std::io::Result<u64> {
    Ok(in_use(&rustix::fs::statvfs(path)?))
}

/// What a disk holds by what the kernel `said` of it: its blocks less
/// those free to an account, which are fewer than those free to root
/// where a filesystem keeps some back, in bytes by the size its blocks
/// are counted in, which isn't always the size it reads by.
fn in_use(said: &rustix::fs::StatVfs) -> u64 {
    let blocks = said.f_blocks.saturating_sub(said.f_bavail);
    blocks.saturating_mul(said.f_frsize)
}

/// How much swapped memory the kernel's list says its swap files hold
/// now, in one read of that list. It's for seeing that swap moved, as
/// `used_at_a_glance` is for a disk: `answer` says each file's.
#[must_use]
pub fn swapped_at_a_glance(env: &Env) -> u64 {
    // A machine that keeps no such list has no swap file, as `answer`
    // takes it: nothing is swapped to one.
    let listed = std::fs::read_to_string(env.processes.join("swaps")).unwrap_or_default();
    let files = crate::accounting::swap_files(&listed);
    files.iter().map(|swap| swap.used).sum()
}

/// The files `answer` reads that a guard keeps or the machine or the
/// account declares, and the night's word where the machine's config
/// names one, so whoever holds an answer ready can see when one
/// moved without reading the disk again. The quests' READMEs and the
/// records of who holds a tree, which say whether an owner of the
/// store's roots has ended, are none of them, being a file a quest
/// and a file a tree: that word is as fresh as the last answer read
/// whole.
#[must_use]
pub fn kept_files(env: &Env) -> Vec<std::path::PathBuf> {
    let short = super::short::declared(env).map(|named| named.file);
    let kept = vec![
        env.system_state.join(crate::accounting::KEPT),
        env.system_state.join(crate::written::FILE),
        env.system_state.join(crate::store_kept::FILE),
        env.system_state.join(crate::least::FILE),
        env.state.join(crate::swap::FILE),
        env.state.join(crate::least::FILE),
        env.state.join(crate::ledger::FILE),
        env.system_config.clone(),
        env.config.clone(),
    ];
    kept.into_iter().chain(short).collect()
}

/// The account of the disk `path` is on.
pub(super) fn account(
    env: &Env,
    path: &Path,
    context: &Context,
    out: &mut dyn Write,
) -> Result<(), Failure> {
    let unread = |error: std::io::Error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            Failure::new(Exit::NotFound, format!("{} isn't there", path.display()))
        } else {
            failed(error)
        }
    };
    if context.format().is_json() {
        let answer = answer(env, path).map_err(unread)?;
        return context.answer_to(out, &answer).map_err(failed);
    }
    let account = disk(env, path).map_err(unread)?;
    let Beside {
        peaks,
        written,
        store,
        ends,
        short,
        ..
    } = Beside::of(env);
    let whole = account.lines().iter().map(|(_, bytes)| bytes).sum();
    let opening = format!(
        "{} is on a {} disk: {} used as the guard counts it ({}), {} free for files.",
        path.display(),
        size(account.size),
        size(account.used()),
        share(account.used(), account.size),
        size(account.free),
    );
    let mut blocks = vec![layout::paragraph(&opening, 0, context.room.for_prose())];
    let lines: Vec<Vec<String>> = account
        .lines()
        .into_iter()
        .map(|(name, bytes)| vec![name.to_owned(), size(bytes), share(bytes, whole)])
        .collect();
    blocks.push(layout::table_in(
        &LINES,
        &lines,
        &context.out,
        context.room,
        &[],
    ));
    if account.pool.is_some() {
        let free = "Free for files is the data chunks' empty room and what's unallocated. \
                    The metadata chunks' empty room counts as used: only a balance hands \
                    those chunks back.";
        blocks.push(layout::paragraph(free, 0, context.room.for_prose()));
    }
    if let Some(said) = super::short::words(short.as_ref(), &account.path) {
        blocks.push(layout::paragraph(&said, 0, context.room.for_prose()));
    }
    let mut held: Vec<&Class> = account.classes.iter().collect();
    held.sort_by(|one, other| other.own.cmp(&one.own).then(one.name.cmp(&other.name)));
    let mut classes: Vec<Vec<String>> = held.into_iter().map(class_said).collect();
    if account.between > 0 {
        let between = size(account.between);
        classes.push(vec![
            BETWEEN.to_owned(),
            between,
            String::new(),
            String::new(),
        ]);
    }
    classes.push(vec![
        UNCOUNTED.to_owned(),
        size(account.uncounted()),
        String::new(),
        String::new(),
    ]);
    blocks.push(layout::table_in(
        &CLASSES,
        &classes,
        &context.out,
        context.room,
        &[3],
    ));
    for said in counted_said(&account) {
        blocks.push(layout::paragraph(&said, 0, context.room.for_prose()));
    }
    let items = items_said(&account.classes);
    if !items.is_empty() {
        blocks.push(layout::table_in(
            &ITEMS,
            &items,
            &context.out,
            context.room,
            &[2],
        ));
    }
    blocks.extend(super::budgets::blocks(env, &account, context));
    blocks.push(swapping(&account));
    if let Some(most) = peaks_in_words(&peaks).filter(|_| !account.swap.is_empty()) {
        blocks.push(layout::paragraph(&most, 0, context.room.for_prose()));
    }
    blocks.extend(super::written::blocks(&written, context));
    blocks.extend(super::store::blocks(store.as_ref(), &ends, context));
    out.write_all(layout::joined(blocks).as_bytes())
        .map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::in_use;
    use rustix::fs::{StatVfs, StatVfsMountFlags};

    // A path is resolved by asking after each folder on the way, and a
    // mount whose server is gone never answers: one typed on a mount
    // served from elsewhere is refused by the kernel's list of mounts
    // before anything is asked of it. Most Macs mount homes kept on a
    // network when one is first opened; a Mac with no such mount has
    // nothing here to refuse.
    #[test]
    #[cfg(target_os = "macos")]
    fn a_path_typed_on_a_mount_served_from_elsewhere_is_refused_before_it_is_resolved() {
        let asks = || {
            let mounts = crate::pool::mounts().unwrap();
            let away = mounts.iter().filter(|(_, own)| !own);
            let resolved = |(on, _): &(std::path::PathBuf, bool)| {
                let refused = super::resolved(&on.join("anyone"));
                refused.is_err_and(|error| crate::pool::is_away(&error))
            };
            let here = super::resolved(std::path::Path::new("/")).unwrap();
            (away.map(resolved).collect::<Vec<_>>(), here)
        };
        let (refused, here) = std::thread::spawn(asks).join().unwrap();
        if refused.is_empty() {
            say!("no mount of this Mac's is served from elsewhere: not run");
        }
        assert_eq!(
            (refused.iter().all(|refused| *refused), here.as_path()),
            (true, std::path::Path::new("/")),
            "a path typed on a mount served from elsewhere was asked after, or this \
             Mac's own root wasn't resolved"
        );
    }

    /// What a kernel says of a disk of `blocks` blocks of 4 KiB, read
    /// by 64 KiB, with `free` of them free and `ours` free to an
    /// account.
    fn said(blocks: u64, free: u64, ours: u64) -> StatVfs {
        StatVfs {
            f_bsize: 65_536,
            f_frsize: 4096,
            f_blocks: blocks,
            f_bfree: free,
            f_bavail: ours,
            f_files: 0,
            f_ffree: 0,
            f_favail: 0,
            f_fsid: 0,
            f_flag: StatVfsMountFlags::empty(),
            f_namemax: 255,
        }
    }

    // The case over a real disk (tests/guard/account_kept_files.rs)
    // runs where a filesystem keeps no block back from an account and
    // counts its blocks in the size it reads by, so there either pair
    // of the kernel's figures could stand for the other. Here each
    // pair differs.
    #[test]
    fn a_disk_holds_its_blocks_less_those_free_to_an_account_in_the_size_they_are_counted_in() {
        assert_eq!(
            in_use(&said(1000, 400, 300)),
            700 * 4096,
            "what a disk holds isn't its blocks less those free to an account, 300 of the \
             400 free, in the 4 KiB they are counted in and not the 64 KiB it reads by"
        );
        assert_eq!(
            in_use(&said(1000, 1200, 1100)),
            0,
            "a disk said to have more blocks free than it has holds something"
        );
        assert_eq!(
            in_use(&said(u64::MAX, 0, 0)),
            u64::MAX,
            "a disk said to hold more bytes than can be counted isn't said to hold the most \
             that can"
        );
    }
}
