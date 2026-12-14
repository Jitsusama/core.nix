//! A diff read change by change with no line around one: where each
//! lies in the newer side, the lines it takes out and the lines it
//! lays.
//!
//! Git says how many lines each change takes out and lays, and they
//! are counted off as it says, so a line of a file that reads as one
//! of a diff's own headings is never taken for one.

use std::path::Path;

/// The diff asked for: each change alone, both sides named as git
/// names them unasked, and nothing of the asker's colour, external
/// diff, `textconv`, renames, diff algorithm or indent heuristic,
/// which move where a change is said to lie. Every file is read as
/// text: one git takes for no text, or an attribute marks as none,
/// has lines main and the head changed all the same, and a diff
/// that names none of them would pass the terms on nothing.
const SHAPE: [&str; 12] = [
    "diff",
    "--text",
    "--diff-algorithm=myers",
    "--no-indent-heuristic",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
    "--no-renames",
    "--src-prefix=a/",
    "--dst-prefix=b/",
    "--inter-hunk-context=0",
    "--unified=0",
];

/// One change of a diff.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// The file as git names it: the newer side's name, or the
    /// older's where the newer has no such file.
    pub file: String,
    /// The line of the newer side its first laid line is, or, where
    /// it lays none, the line it took lines out after.
    pub at: usize,
    /// The lines it takes out.
    pub out: Vec<String>,
    /// The lines it lays.
    pub laid: Vec<String>,
}

impl Change {
    /// The first and the last line of the newer side it covers: one
    /// that lays no line covers the line it took lines out after and
    /// the next.
    pub fn covers(&self) -> (usize, usize) {
        match self.laid.len() {
            0 => (self.at, self.at + 1),
            laid => (self.at, self.at + laid - 1),
        }
    }
}

/// The changes from `from` to `to` in the repository at `repo`, of
/// `only` where a file is named, or of each file under it where a
/// folder is, and of every file where none is.
pub fn between(
    repo: &Path,
    from: &str,
    to: &str,
    only: Option<&str>,
) -> Result<Vec<Change>, String> {
    let literal = only.map(|file| format!(":(literal){file}"));
    let mut asked = SHAPE.to_vec();
    asked.extend([from, to, "--"]);
    asked.extend(literal.as_deref());
    Ok(read(&crate::said_at(repo, &asked)?))
}

/// The changes `diff` holds, a diff of [`SHAPE`].
pub fn read(diff: &str) -> Vec<Change> {
    let mut changes: Vec<Change> = Vec::new();
    let mut file = String::new();
    let (mut out, mut laid) = (0_usize, 0_usize);
    for line in diff.split('\n') {
        let taken = line.strip_prefix('-').filter(|_| out > 0);
        let lays = line.strip_prefix('+').filter(|_| out == 0 && laid > 0);
        match (changes.last_mut(), taken, lays) {
            (Some(change), Some(taken), _) => {
                change.out.push(taken.to_owned());
                out -= 1;
            }
            (Some(change), None, Some(lays)) => {
                change.laid.push(lays.to_owned());
                laid -= 1;
            }
            _ => {
                if let Some((at, counts)) = heading(line) {
                    (out, laid) = counts;
                    changes.push(Change {
                        file: file.clone(),
                        at,
                        out: Vec::new(),
                        laid: Vec::new(),
                    });
                } else if let Some(side) = side(line) {
                    file = side;
                }
            }
        }
    }
    changes
}

/// Where a change's heading says it lies in the newer side, and how
/// many lines it takes out and lays: nothing of a line that is none.
fn heading(line: &str) -> Option<(usize, (usize, usize))> {
    let mut sides = line.strip_prefix("@@ -")?.split(' ');
    let (_, out) = span(sides.next()?)?;
    let (at, laid) = span(sides.next()?.strip_prefix('+')?)?;
    Some((at, (out, laid)))
}

/// A side of a heading, `LINE,COUNT`, or `LINE` alone for one line.
fn span(said: &str) -> Option<(usize, usize)> {
    let (at, count) = said.split_once(',').unwrap_or((said, "1"));
    Some((at.parse().ok()?, count.parse().ok()?))
}

/// The file a line naming a side of a diff names: nothing of a line
/// that names none, or names the side a file isn't on. A name git
/// quotes is kept as it quotes it; one that holds a space git ends
/// with a tab, which is no letter of the name and is cut.
fn side(line: &str) -> Option<String> {
    let named = line
        .strip_prefix("+++ ")
        .or_else(|| line.strip_prefix("--- "))?;
    let file = named
        .strip_prefix("a/")
        .or_else(|| named.strip_prefix("b/"))
        .unwrap_or(named);
    let file = file
        .strip_suffix('\t')
        .filter(|name| name.contains(' '))
        .unwrap_or(file);
    (named != "/dev/null").then(|| file.to_owned())
}
