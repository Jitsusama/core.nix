//! The lines a change adds that set a pin, read from git's patch of
//! it. The patch is followed line by line, as git wrote it: a file's
//! name is read only between hunks, and each hunk is counted off by
//! its header. A removed line reading `-- x` and an added one reading
//! `++ b/NAME` look like a file's two names, and read as that they
//! hid the added line and booked the pins after it to a file the head
//! never touched. A patch that can't be followed is why not, never a
//! patch with no pin: what can't be read can't be vouched for.

use std::path::Path;

use super::same::pins_in_file;
use crate::git_at;

/// Each line `commit` adds from `base`, in the repo at `repo`, that sets
/// a pin, with its file as git's patch names it. Renames are read as a
/// removal and an addition, so a pin moved with its file is still one
/// added. Every file is asked of git as text, so neither a binary one
/// nor one the head's own `.gitattributes` marks `-diff` hides its
/// lines, and of source only a line naming a fetcher is taken; a
/// file git still says only differs is taken as one that couldn't be
/// read. The patch is asked for with no line of context, between
/// hunks as within them, whatever the asker's config gives a diff.
pub(super) fn added_pins(
    repo: &Path,
    base: &str,
    commit: &str,
) -> Result<Vec<(String, String)>, String> {
    let diff = git_at(
        repo,
        &[
            "-c",
            "core.quotePath=false",
            "diff",
            "--no-renames",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "--text",
            "--unified=0",
            "--inter-hunk-context=0",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            base,
            commit,
        ],
    )?;
    pins_in(&diff)
}

/// Each added line of `diff`, a patch with no line of context, that
/// sets a pin, with its file; of source, only one that names a
/// fetcher (`same::pins_in_file`). A line that is neither a hunk's own, by
/// its header's count, nor one git puts between hunks is where the
/// patch can't be followed: a line of context, which an asker's
/// config once put in, ran a count long and let the pin after it
/// pass for a line between hunks.
fn pins_in(diff: &str) -> Result<Vec<(String, String)>, String> {
    let lost = |line: &str| format!("git's patch can't be followed at: {line}");
    // The file being read, and the lines its hunk still holds: those
    // it removes and those it adds.
    let mut file = "";
    let mut left = (0, 0);
    let mut pins = Vec::new();
    for line in diff.lines() {
        if left == (0, 0) {
            if let Some(counts) = line.strip_prefix("@@ -") {
                left = hunk(counts).ok_or_else(|| lost(line))?;
            } else if let Some(path) = line.strip_prefix("+++ ") {
                file = path.strip_prefix("b/").unwrap_or(path);
            } else if line.starts_with("Binary files ") || line.starts_with("GIT binary patch") {
                return Err(format!("git read a file only as binary: {line}"));
            } else if line.starts_with('+') || (line.starts_with('-') && !line.starts_with("--- "))
            {
                return Err(lost(line));
            }
            continue;
        }
        let side = match line.as_bytes().first() {
            // Git's note that a file ends with no newline is no line of it.
            Some(b'\\') => continue,
            Some(b'-') => &mut left.0,
            Some(b'+') => &mut left.1,
            _ => return Err(lost(line)),
        };
        *side = side.checked_sub(1).ok_or_else(|| lost(line))?;
        if let Some(added) = line.strip_prefix('+')
            && pins_in_file(file, added)
        {
            pins.push((file.to_owned(), added.trim().to_owned()));
        }
    }
    if left == (0, 0) {
        Ok(pins)
    } else {
        Err("git's patch ends inside a hunk".to_owned())
    }
}

/// How many lines the hunk removes and how many it adds, whose header
/// reads `@@ -` and then `counts`: each side one where it gives no
/// count.
fn hunk(counts: &str) -> Option<(usize, usize)> {
    let mut sides = counts.split(' ');
    let lines = |side: &str| {
        side.split_once(',')
            .map_or(Some(1), |(_, lines)| lines.parse().ok())
    };
    let removed = lines(sides.next()?)?;
    let added = lines(sides.next()?.strip_prefix('+')?)?;
    Some((removed, added))
}

#[cfg(test)]
mod tests;
