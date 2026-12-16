//! A run that came back: weighed first, and only then kept.
//!
//! What a run says of itself is held to what was asked before its log
//! is taken. A run that isn't counted leaves what was carried where it
//! is, and nothing in the log of the test's run: the run then made
//! here writes on in that log and is judged by the whole of it, so
//! another machine's lines there would be read as its own.

use std::fs;
use std::io::{self, Write as _};
use std::path::Path;

use super::{Asked, Plan, With, counted, plain, small, told};

/// What a run that came back says of itself, where it says all a run
/// counted must.
pub(super) struct Told {
    /// The machine it was made on, by its name.
    pub(super) machine: String,
    /// Its exit: nought, or a failure's where the plan counts one
    /// where it was made.
    pub(super) exit: i32,
    /// Its carried log's hash, which reads where it is counted.
    hash: Option<String>,
    /// What it wrote of itself.
    said: String,
}

/// A run counted from another machine.
pub(super) struct Back {
    /// The machine it was made on, by its name.
    pub(super) machine: String,
    /// That machine's own id, `-` where it said none that is plain.
    pub(super) id: String,
    /// Its log's hash.
    pub(super) log: String,
    /// Its exit, as `Told` has it.
    pub(super) exit: i32,
}

/// What the run `tag` says of itself, where it is counted against
/// `asked` and `pinned`, a pass or, where the plan counts one there, a
/// failure: else why it isn't counted. Nothing carried is moved.
pub(super) fn told_of(
    plan: &Plan,
    tag: &str,
    asked: &Asked,
    pinned: Option<&str>,
    with: &With,
) -> Result<Told, String> {
    let out = plan.carried.join(tag).join("out");
    let end = small(&plan.ended.join(tag))?;
    let said = small(&out.join("said"))?;
    let hash = (with.hash)(&out.join("log"));
    let (machine, exit) = if plan.alone.is_some() {
        let (machine, exit) = told::agreed(&end, &said, hash.as_deref(), asked, pinned)?;
        match (exit != 0).then(|| told::not_the_tests(exit)).flatten() {
            Some(why) => return Err(why),
            None => (machine, exit),
        }
    } else {
        (counted(&end, &said, hash.as_deref(), asked, pinned)?, 0)
    };
    Ok(Told {
        machine,
        exit,
        hash,
        said,
    })
}

/// Keep the run `tag`, which said `told`, as the test's: its log
/// written on to `log` under a line naming the machine, and what was
/// carried taken away. Where the log can't be kept, why, what was
/// carried left where it is.
pub(super) fn kept(plan: &Plan, tag: &str, told: Told, log: &Path) -> Result<Back, String> {
    let Told {
        machine,
        exit,
        hash,
        said,
    } = told;
    // The log goes from one file to the other and is never held whole:
    // a VM test's log runs to megabytes.
    let mut from = fs::File::open(plan.carried.join(tag).join("out/log"))
        .map_err(|error| format!("its log doesn't read: {error}"))?;
    fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(log)
        .and_then(|mut log| {
            let stood = log.metadata()?.len();
            writeln!(log, "merge-net: run on {machine} as {tag}; its log follows")
                .and_then(|()| io::copy(&mut from, &mut log).map(|_| ()))
                // A log kept in part is cut back to what stood there:
                // the run then made here is judged by the whole file.
                .map_err(|error| match log.set_len(stood) {
                    Ok(()) => error,
                    Err(left) => io::Error::other(format!(
                        "{error}; the part written stays there, since {left}"
                    )),
                })
        })
        .map_err(|error| format!("its log couldn't be kept in {}: {error}", log.display()))?;
    // What was carried is kept in `log` now; a folder that stays costs
    // only its disk, and the next run's has another name.
    let _ = fs::remove_dir_all(plan.carried.join(tag));
    let id = said
        .lines()
        .find_map(|line| line.strip_prefix("id "))
        .map(str::trim)
        .filter(|id| plain(id))
        .unwrap_or("-");
    Ok(Back {
        machine,
        id: id.to_owned(),
        // Counted, so the log carried has a hash that reads.
        log: hash.unwrap_or_default(),
        exit,
    })
}
