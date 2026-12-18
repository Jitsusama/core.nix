//! A head that moves mycelium's folder merges on its writers' gate,
//! passed at that head on a machine lent for builds.
//!
//! Until 12 December 2026 mycelium was a repository of its own, whose
//! heads merged on `scripts/writers-gate.sh`. That day it became this
//! repository's folder `mycelium/` (#10112), and `ready` knew nothing
//! of that gate: a head moving the folder merged on the checks
//! changed-checks names, and the gate was kept only by a writer
//! remembering it.
//!
//! The gate runs on a machine lent for builds and never beside a
//! writer's seat, and what it leaves is carried back to the machine
//! that laid the run: the folder its `WRITERS_GATE_OUT` named, holding
//! `gate-HEAD8.log`, cut short as a run begins and closed by one line
//! `rc=N` as it ends. The log is the head's, so a pass is its own
//! end. The gate writes `rc.txt` beside it, the same `rc=N`, but that
//! file is the folder's, the last run's whatever its head: `ready`
//! asked for it too until a folder two heads ran into was refused for
//! the other head's end, and judges by it no more: where the head has
//! no log, it is said beside the refusal as the folder's last run's
//! end, so a run that failed is told from a folder mistyped. `ready`
//! reads the folder
//! that word names where it is asked, and no other. The gate's own
//! default, a folder under the temporary one, would be met only by a
//! gate run in place, which that road forbids.
//!
//! A pass is one head's, judged as itself. The log's line opening
//! `head FULLSHA base ` names the head whole, and ` tip none` after
//! the base says nothing was laid over it: a run with a tip judges
//! what the tip holds, which is another head's pass. One head is
//! lent another's all the same: one made again on main that has no
//! log of its own in the folder and differs from git's merge of the
//! other with main in pages alone, which is told as lent (`lent.rs`).
//!
//! The road says main's copy of the gate runs. Where the log says
//! which did, in a line `program BLOB`, the blob is held to main's
//! copies from the head's merge base on. Where it doesn't, as the
//! log of a copy from before the gate wrote that line doesn't, that
//! is told and holds nothing.
//!
//! The gate judges a head's address by a rule it reads from main,
//! and says which copy it read in a line `rule BLOB`. That blob is
//! held to main's copies of the rule by the same term, and a log
//! with no such line, as a copy of the gate from before the rule was
//! a file of its own leaves, is told as holding none.
//!
//! How a step of tests is run and a silent one caught is a part of
//! the gate kept in a file of its own, which the gate reads from
//! main as it reads the rule and names in a line `watched BLOB`.
//! That blob is held to main's copies of the part by the same term.
//! Where main at the head's merge base holds the part and holds it
//! still, a log with no such line is no pass, since a gate that read
//! none of main's ran it. Where that base is older than the part, or
//! main has taken the part back, a log without the line is told as
//! owing none, so a run from before the part stands for a head cut
//! before it.
//!
//! changed-checks leaves to this gate the checks that build the
//! crate again to run its tests (`left-to-the-gate.txt`, read at the
//! head's merge base, as changed-checks reads it), so its pass at
//! such a head says nothing of them. Where that base's list names a
//! check, the pass is held to having built the library, by the
//! head's own log: it says which copy of the gate ran, which is then
//! main's, red where the build compiled nothing of the head's, and
//! it holds the line the gate writes as that build ends well. The
//! folder's `lib-build.out` is its last run's, whichever head's, as
//! `rc.txt` is, and isn't read.
//!
//! A head that moves nothing compiled under the crate's folder is
//! let off the library's tests by main's copy of the gate
//! (`mycelium/scripts/writers-gate-left.sh`), which then builds no
//! library and says in a line opening `left to the landed run: `
//! what it left, at which head. That line stands in the build's
//! place where the head it names is the one asked of, and the yes
//! says that the checks changed-checks left to the gate are then run
//! by nothing before the merge: the run on the main that holds it
//! speaks for them, and a red there is one revert by the head's
//! writer.
//!
//! Nothing signs the folder, as nothing signs nix-offload's record of
//! what passed. It keeps a writer from forgetting the gate, not from
//! writing the log by hand.

use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use crate::state::short;

pub mod lent;

/// The word naming the folder a writers' gate left.
pub const FOLDER: &str = "WRITERS_GATE_OUT";

/// The folder whose moves the writers' gate judges.
const JUDGED: &str = "mycelium/";

/// The gate's own text, as the tree keeps it.
const PROGRAM: &str = "mycelium/scripts/writers-gate.sh";

/// The rule the gate judges a head's address by, as the tree keeps
/// it.
const RULE: &str = "mycelium/scripts/writers-gate-address.sh";

/// The part of the gate that runs a step of tests and catches a
/// silent one, as the tree keeps it.
const WATCHED: &str = "mycelium/scripts/writers-gate-watched.sh";

/// The checks changed-checks leaves to this gate, as the tree lists
/// them.
const LEFT: &str = "tools/merge-net/left-to-the-gate.txt";

/// What opens the line a gate's log names the copy that ran by.
const RAN: &str = "program ";

/// What opens the line a gate writes into its log as the library's
/// build ends well.
const BUILT: &str = "lib-build-rc=0 ";

/// What opens the line a gate writes into its log where it built no
/// library, having let off its tests a head that moves nothing
/// compiled under the crate's folder.
const LET_OFF: &str = "left to the landed run: ";

/// What stands in that line ahead of the head it was let off at,
/// the first twelve of its name.
const LET_OFF_AT: &str = " neither built nor run at ";

/// Whether `files`, a head's change, moves what the writers' gate
/// judges.
pub fn asked_of(files: &[String]) -> bool {
    files.iter().any(|file| file.starts_with(JUDGED))
}

/// The file of a gate's folder that says a pass, as read, or `None`
/// where the folder holds none.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Left {
    /// The log named for the head, whole.
    pub log: Option<String>,
}

/// The first eight letters of `commit`, as the gate names its log.
fn eight(commit: &str) -> &str {
    commit.get(..8).unwrap_or(commit)
}

/// What `folder` holds of a gate run at `commit`.
pub fn left_in(folder: &Path, commit: &str) -> Left {
    let log = folder.join(format!("gate-{}.log", eight(commit)));
    Left {
        // A file that isn't there, or can't be read, is no part of a
        // pass, and the head is refused in words that say the folder
        // holds none.
        log: fs::read_to_string(log).ok(),
    }
}

/// What more `folder` says where `left` holds no log of the head's,
/// which alone tells nobody a folder mistyped from a run that wrote
/// none: that no folder is there, or how the last run into it ended
/// by its `rc.txt`, whichever head's that was. Nothing where the log
/// is there.
pub(super) fn without(folder: &Path, left: &Left) -> String {
    if left.log.is_some() {
        return String::new();
    }
    if !folder.is_dir() {
        return ", and no folder is there".to_owned();
    }
    // A file that isn't there, or can't be read, says no run's end,
    // which is what is then said of the folder.
    let last = fs::read_to_string(folder.join("rc.txt")).unwrap_or_default();
    match ended(&last) {
        Some(end) => format!(
            "; the last run into that folder, whichever head's it was, ended {}",
            super::plainly(end)
        ),
        None => "; the folder is there, and its rc.txt says no run's end".to_owned(),
    }
}

/// The head, the base and the tip the log's line of them names, where
/// it reads as a gate writes it: `head SHA base SHA tip TIP`, and more
/// after.
fn laid(log: &str) -> Option<(&str, &str, &str)> {
    let line = log.lines().find(|line| line.starts_with("head "))?;
    let words: Vec<&str> = line.split(' ').collect();
    match words.as_slice() {
        ["head", head, "base", base, "tip", tip, ..] => Some((head, base, tip)),
        _ => None,
    }
}

/// How the run a log is of ended, in the gate's own last word of it:
/// the last line opening `rc=`, or `None` where the run wrote none.
fn ended(log: &str) -> Option<&str> {
    log.lines()
        .rev()
        .map(str::trim)
        .find(|line| line.starts_with("rc="))
}

/// The log of `left` and the base its run named, where `left` is a
/// run of `commit`'s own that ended 0 with no tip laid over the head:
/// what is wrong with it where it isn't. The harness's gate leaves
/// a log of the same name and is read by this too (`harness.rs`).
pub(super) fn own_run<'a>(commit: &str, left: &'a Left) -> Result<(&'a str, &'a str), String> {
    let log = left
        .log
        .as_deref()
        .ok_or_else(|| format!("it holds no gate-{}.log", eight(commit)))?;
    let (head, base, tip) = laid(log).ok_or(
        "its log holds no line that reads `head SHA base SHA tip none`, as the gate \
         writes once its head is laid",
    )?;
    if head != commit {
        return Err(format!(
            "its log is a run's at {}, another head",
            super::plainly(short(head))
        ));
    }
    if tip != "none" {
        return Err(format!(
            "its run laid the tip {} over the head, so it judged that tip and not the \
             head as itself",
            super::plainly(short(tip))
        ));
    }
    match ended(log) {
        Some("rc=0") => {}
        Some(end) => {
            return Err(format!(
                "its log ends this head's own run with {}, not rc=0",
                super::plainly(end)
            ));
        }
        None => {
            return Err(
                "its log holds no line `rc=N`, which the gate writes last, so \
                        this head's own run is still going or was stopped"
                    .to_owned(),
            );
        }
    }
    Ok((log, base))
}

/// Whether `left` is a pass of `commit`'s own: what is wrong with it
/// where it isn't, and where it is, whether its log said the gate ran
/// as one of `copies`, main's. The harness's gate leaves files of the
/// same names, and a log holding the line that gate alone writes is
/// its run and none of this one's (`harness.rs`).
pub fn passed(commit: &str, left: &Left, copies: &[String]) -> Result<bool, String> {
    let (log, _) = own_run(commit, left)?;
    let harnesss = super::harness::JUDGES;
    if log.lines().any(|line| line.starts_with(harnesss)) {
        return Err(format!(
            "its log holds a line opening «{harnesss}», which the harness's gate writes, \
             so it is that gate's run and not the writers'"
        ));
    }
    named(log, RAN, copies).map_err(|program| {
        format!(
            "its log says the gate ran as {}, which is no copy of {PROGRAM} that main \
             has held from the head's merge base on",
            super::plainly(short(program))
        )
    })
}

/// Whether the first line of `log` opening `word` names one of
/// `copies`: not, where no line opens so, and what it names where
/// that is none of them.
fn named<'a>(log: &'a str, word: &str, copies: &[String]) -> Result<bool, &'a str> {
    let Some(name) = log.lines().find_map(|line| line.strip_prefix(word)) else {
        return Ok(false);
    };
    let name = name.trim();
    if copies.iter().any(|copy| copy == name) {
        Ok(true)
    } else {
        Err(name)
    }
}

/// Whether the log of `left`, a pass, says its run judged the head's
/// address by one of `copies`, main's of the rule: not, where it
/// names no rule, and what is wrong where the one it names is none
/// of them.
fn ruled(left: &Left, copies: &[String]) -> Result<bool, String> {
    // A pass has a log; no log names no rule.
    let log = left.log.as_deref().unwrap_or_default();
    named(log, "rule ", copies).map_err(|rule| {
        format!(
            "its log says the head's address was judged by the rule {}, which is no \
             copy of {RULE} that main has held from the head's merge base on",
            super::plainly(short(rule))
        )
    })
}

/// What a head with no pass is told: `why`, then how one is made and
/// brought here.
fn refusal(commit: &str, why: &str) -> String {
    format!(
        "{} moves {JUDGED}, which merges on its writers' gate passed at the head, and \
         {why}; {}",
        short(commit),
        made(commit)
    )
}

/// How a pass of `commit` is made and brought here.
fn made(commit: &str) -> String {
    format!(
        "run main's copy of {PROGRAM} at {commit}, with no tip, on a machine lent for \
         builds, and once the folder it left is carried back here ask again as \
         `{FOLDER}=THAT-FOLDER merge-net ready {commit}`"
    )
}

/// What a head no folder is named for is told. Nothing was read, so
/// its pass may lie in a folder on another machine: a head the gate
/// has passed is asked of again where it is merged once main moves a
/// file of its own, and on 18 December such a head was told to run
/// the gate, where an ask beside its pass would have answered in
/// minutes. So the way that runs nothing is said first: an ask where
/// that folder is read.
fn unread(commit: &str) -> String {
    format!(
        "{} moves {JUDGED}, which merges on its writers' gate passed at the head, and \
         {FOLDER} names no folder here to read that pass from; where the gate has passed \
         at {commit} on another machine, run nothing again: ask ready where the folder \
         that run left is read, as on a machine lent for builds at the newer main (where \
         a road's rdy-lay.sh is laid it lays that ask, and its header says its words); \
         where it hasn't, {}",
        short(commit),
        made(commit)
    )
}

/// Whether the writers' gate lets `commit`, whose change is `files`,
/// merge, by the folder `named` and main's `copies` of a file of the
/// gate's it is asked for: what is told of a pass that stands, nothing
/// where none is asked, and the refusal where one is owed.
pub fn judged(
    commit: &str,
    files: &[String],
    named: Option<&Path>,
    copies: &dyn Fn(&str) -> Vec<String>,
) -> Result<Option<String>, String> {
    if !asked_of(files) {
        return Ok(None);
    }
    let Some(folder) = named else {
        // No pass was read, so this no learns nothing of the head and
        // is written over no yes GitHub holds on it (`stands.rs`). On
        // 17 December a seat about to merge asked again with no
        // folder named, and its refusal took the yes from heads the
        // gate had passed, minutes after each was said.
        return Err(super::stands::unjudged(unread(commit)));
    };
    let shown = super::plainly(&folder.display().to_string());
    let left = left_in(folder, commit);
    let held = passed(commit, &left, &copies(PROGRAM))
        .and_then(|program| Ok((program, ruled(&left, &copies(RULE))?)));
    match held {
        Ok((program, rule)) => {
            let ran = if program { ", run as main's copy" } else { "" };
            let by = if rule {
                ", the head's address judged by main's copy of the rule"
            } else {
                ""
            };
            let unsaid = match (program, rule) {
                (true, true) => "",
                (true, false) => {
                    "; its log names no copy of the rule the head's address is judged \
                     by, so none is held to main's"
                }
                (false, _) => {
                    "; its log doesn't say which copy of the gate ran, so that it was \
                     main's is its writer's word"
                }
            };
            Ok(Some(format!(
                "the writers' gate passed at {}{ran}{by} ({shown}){unsaid}",
                short(commit)
            )))
        }
        Err(wrong) => Err(refusal(
            commit,
            &format!(
                "the folder {FOLDER} names, {shown}, is no pass of it: {wrong}{}",
                without(folder, &left)
            ),
        )),
    }
}

/// Main's copies of `file`, the gate or one it reads, that a pass of
/// `commit` may have run as, in the repository at `repo`: each that
/// `main`'s own line, its first parents, held from the head's merge
/// base with it on. A gate is laid as main's copy of its day, so a
/// head gated before main moved the file and asked of after ran a
/// copy that is neither end's, and its pass stands.
fn copies(repo: &Path, commit: &str, main: &str, file: &str) -> Vec<String> {
    let git = |arguments: &[&str]| crate::git_at(repo, arguments);
    // No merge base, or a log git couldn't give, leaves main's own
    // copy alone to hold the pass to, which refuses another.
    let base = git(&["merge-base", main, commit]).ok();
    let between = base.as_deref().map_or_else(String::new, |base| {
        let range = format!("{base}..{main}");
        git(&["log", "--first-parent", "--format=%H", &range, "--", file]).unwrap_or_default()
    });
    base.iter()
        .map(String::as_str)
        .chain(between.lines())
        .chain([main])
        .filter_map(|at| git(&["rev-parse", &format!("{at}:{file}")]).ok())
        .collect()
}

/// Why a pass of `commit` owes no line naming `file`, a part of the
/// gate, in the repository at `repo`, and nothing where it owes one:
/// main held none at the head's merge base with `main`, or holds none
/// now, as a gate laid as main's copy of its day then names none. The
/// base is main as it is where the two share no commit, as a pass is
/// then held to main's copy alone.
fn unowed(repo: &Path, commit: &str, main: &str, file: &str) -> Option<String> {
    let git = |arguments: &[&str]| crate::git_at(repo, arguments);
    let holds = |at: &str| git(&["rev-parse", &format!("{at}:{file}")]).is_ok();
    let base = git(&["merge-base", main, commit]).unwrap_or_else(|_| main.to_owned());
    if !holds(&base) {
        return Some(format!("main held no {file} at the head's merge base"));
    }
    (!holds(main)).then(|| format!("main holds no {file} now"))
}

/// `told`, a pass that stands in `folder`, held to the part of the
/// gate that watched its steps: one of `copies`, main's, and named
/// unless `unowed` says why its log owes no line of one.
fn watched_whole(
    commit: &str,
    told: &str,
    folder: &Path,
    copies: &[String],
    unowed: Option<&str>,
) -> Result<String, String> {
    let left = left_in(folder, commit);
    // A pass has a log; no log names no part.
    let log = left.log.as_deref().unwrap_or_default();
    let wrong = match (named(log, "watched ", copies), unowed) {
        (Ok(true), _) => {
            return Ok(format!(
                "{told}; its steps watched by main's copy of {WATCHED}"
            ));
        }
        (Ok(false), Some(why)) => {
            return Ok(format!("{told}; {why}, so its log owes no line of one"));
        }
        (Ok(false), None) => format!(
            "its log names no copy of {WATCHED}, which main holds at the head's merge \
             base, so the gate that ran read none of main's"
        ),
        (Err(part), _) => format!(
            "its log says its steps were watched by {}, which is no copy of {WATCHED} \
             that main has held from the head's merge base on",
            super::plainly(short(part))
        ),
    };
    Err(refusal(
        commit,
        &format!(
            "the folder {FOLDER} names, {}, is no pass of it: {wrong}",
            super::plainly(&folder.display().to_string())
        ),
    ))
}

/// Whether a list of `text` names a check left to this gate: a line
/// that is neither blank nor a comment.
fn names_one(text: &str) -> bool {
    text.lines()
        .map(str::trim)
        .any(|line| !line.is_empty() && !line.starts_with('#'))
}

/// Whether changed-checks leaves checks to this gate for `commit`, in
/// the repository at `repo`: the list at its merge base with `main`
/// names one. A base with no list, or one git can't read, leaves
/// none, as changed-checks takes it.
fn leaves(repo: &Path, commit: &str, main: &str) -> bool {
    let git = |arguments: &[&str]| crate::git_at(repo, arguments);
    git(&["merge-base", main, commit])
        .and_then(|base| git(&["cat-file", "blob", &format!("{base}:{LEFT}")]))
        .is_ok_and(|list| names_one(&list))
}

/// The head a line of a gate's log says it let off the library's
/// tests: the hex after the words that stand ahead of it, or none
/// where the line is no such line.
fn let_off_at(line: &str) -> Option<&str> {
    let rest = line.strip_prefix(LET_OFF)?;
    let named = &rest[rest.find(LET_OFF_AT)? + LET_OFF_AT.len()..];
    let ends = named
        .find(|letter: char| !letter.is_ascii_hexdigit())
        .unwrap_or(named.len());
    Some(&named[..ends])
}

/// What `log`, the pass of `commit`'s own, says of the library's
/// build: what is told where main's copy of the gate ran and built
/// it, or let that head off it, and what is wrong where nothing
/// says so. A pass that names its copy names one of main's
/// (`passed`).
fn library(log: &str, commit: &str) -> Result<&'static str, String> {
    let says = |opens: &str| log.lines().any(|line| line.starts_with(opens));
    if !says(RAN) {
        return Err(format!(
            "its log doesn't say which copy of the gate ran, and only main's is red where \
             the library's build compiled nothing of the head's, so nothing says that run \
             built the library, and changed-checks leaves to it the checks {LEFT} names"
        ));
    }
    if says(BUILT) {
        Ok("; that run built the library, which the checks changed-checks left to it stand on")
    } else if log
        .lines()
        .any(|line| let_off_at(line) == Some(short(commit)))
    {
        Ok(
            "; that run built no library, since the head moves nothing compiled under the \
             crate's folder, so the checks changed-checks left to it first run on the main \
             that holds the merge, where a red is one revert by the head's writer",
        )
    } else if let Some(line) = log.lines().find(|line| line.starts_with(LET_OFF)) {
        Err(format!(
            "its log's line opening «{}» names {} as the head let off the library's tests, \
             and this head is {}, so nothing says that run let this head off, and \
             changed-checks leaves to it the checks {LEFT} names",
            LET_OFF.trim_end(),
            let_off_at(line)
                .filter(|head| !head.is_empty())
                .map_or_else(|| "no head".to_owned(), super::plainly),
            short(commit)
        ))
    } else {
        Err(format!(
            "its log holds no line opening «{}», so that run didn't build the library, \
             and changed-checks leaves to it the checks {LEFT} names",
            BUILT.trim_end()
        ))
    }
}

/// `told`, a pass that stands in `folder`, held to having built the
/// library where `leaves` says changed-checks left checks to it.
fn built_whole(
    commit: &str,
    told: String,
    folder: &Path,
    leaves: bool,
) -> Result<Option<String>, String> {
    if !leaves {
        return Ok(Some(told));
    }
    let left = left_in(folder, commit);
    match library(left.log.as_deref().unwrap_or_default(), commit) {
        Ok(built) => Ok(Some(format!("{told}{built}"))),
        Err(wrong) => Err(refusal(
            commit,
            &format!(
                "the folder {FOLDER} names, {}, is a pass that says too little: {wrong}",
                super::plainly(&folder.display().to_string())
            ),
        )),
    }
}

/// [`at`], in the repository this ask stands in.
pub fn here(
    commit: &str,
    main: &str,
    files: &[String],
    named: Option<&OsStr>,
) -> Result<Option<String>, String> {
    at(Path::new("."), commit, main, files, named)
}

/// [`its_own`], of the folder `named` in this ask's environment: or,
/// where that folder holds no log of `commit`'s, the pass of another
/// head there that is lent it (`lent.rs`).
fn at(
    repo: &Path,
    commit: &str,
    main: &str,
    files: &[String],
    named: Option<&OsStr>,
) -> Result<Option<String>, String> {
    let named = named.filter(|folder| !folder.is_empty()).map(Path::new);
    match (its_own(repo, commit, main, files, named), named) {
        (Err(owed), Some(folder)) if left_in(folder, commit).log.is_none() => {
            let passed = |lender: &str| its_own(repo, lender, main, files, named);
            let builds = super::merged::builds_here();
            lent::or(repo, (commit, main), folder, owed, &passed, builds)
        }
        (told, _) => told,
    }
}

/// [`judged`], of the folder `named` and the copies git reads in the
/// repository at `repo`, a pass held besides to main's copies of the
/// part that watched its steps, and to having built the library
/// where checks are left to it.
fn its_own(
    repo: &Path,
    commit: &str,
    main: &str,
    files: &[String],
    named: Option<&Path>,
) -> Result<Option<String>, String> {
    let told = judged(commit, files, named, &|file| {
        copies(repo, commit, main, file)
    })?;
    match (told, named) {
        (Some(told), Some(folder)) => {
            let parts = copies(repo, commit, main, WATCHED);
            let unowed = unowed(repo, commit, main, WATCHED);
            let told = watched_whole(commit, &told, folder, &parts, unowed.as_deref())?;
            built_whole(commit, told, folder, leaves(repo, commit, main))
        }
        (told, _) => Ok(told),
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod unread;

#[cfg(test)]
mod let_off;
