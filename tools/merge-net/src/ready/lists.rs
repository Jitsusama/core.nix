//! A head that moves mycelium's folder merges on the counts that
//! folder holds to, asked of the commit the head lands as.
//!
//! mycelium keeps counts that only fall (`mycelium/nix/counts.sh`),
//! and `mycelium/scripts/merge-gate.sh --lists COMMIT` says whether a
//! commit that holds main keeps them, by main's copy of that rule.
//! Until 12 December 2026 no program asked it of a head: the writers'
//! gate (`writers.rs`) never calls it, so a head that raised a count
//! landed unless the script's keeper read it by hand.
//!
//! `ready` asks as the script's own header says to: main's copy, shown
//! whole by git before any of it runs, run in the crate's folder of
//! the checkout `ready` is asked in, of the commit the head lands as
//! (`merged.rs`), since what is judged is main as it would be. Each
//! ask is said as it begins and stopped five minutes past the bound on
//! the script's build, fifteen minutes where its caller named none,
//! since the script fetches main with no limit of its own.
//!
//! The script ends 0 where the commit keeps the counts, the last line
//! it writes being its yes, and 1 where it refuses the commit, the
//! last line it says on standard error saying why, in prose that
//! points at the lines above it, so `ready` says that line whole with
//! those above it. It ends 4 where it judged nothing of the commit: a
//! main that moved since the commit was made, a program the machine
//! lacks, a build of the head's reader that timed out, a command that
//! failed under it, as in a checkout that isn't whole. Its last line
//! on standard error then says what was missing and whose that is to
//! mend. Every other end judged nothing either: 128 where git ended
//! it, 129, 130 or 143 where a signal did, and a 1 whose line is its
//! usage, as a copy from before `--lists` ends.
//!
//! So an end that is no yes is weighed beside what the script says of
//! main itself, which holds main and raises nothing:
//!
//! - A line of the head's with a yes of main is the head's: it is
//!   refused in the script's words.
//! - A line of the head's that main itself ends on too is main's own,
//!   and holds nothing: main's red holds no head. Another line of
//!   main's leaves the head's line its own, and it is refused.
//! - Nothing judged of either is this machine's or the checkout's,
//!   and holds nothing: a refusal that learnt nothing of the head
//!   would turn away work for no reason.
//! - Where the two differ as one fetch that failed would make them,
//!   nothing judged of the head beside a yes of main, or a line of
//!   the head's beside nothing judged of main, the one that judged
//!   nothing is asked once more. Still so, the head gets no yes, as a
//!   no that learnt nothing of it (`stands.rs`): no rise is waved
//!   through on a fault of the moment, and none is laid to a head.
//! - Nothing judged of the head beside a line of main's own is read
//!   the same way, the head asked once more and then given no yes. A
//!   head can end the script with nothing judged, as by a reader that
//!   builds past the bound, so while main is red by its own counts a
//!   rise would else go by unread. Its cost is a head that a machine's
//!   fault ended, which gets no yes here while the fault lasts, as it
//!   gets none beside a yes of main.
//!
//! The script fetches main itself, so a main that moved since `ready`
//! read it is one the head's landing doesn't hold, and the script
//! judges nothing on a line saying so, of the landing and of the
//! older main alike. That is never told as main's own line: main is
//! not red, it moved. No yes of such a weighing stands past a main
//! that moved (`weighed/apart.rs`), and the weighing made again asks
//! the counts over the newer, so nothing goes by unjudged. So where no yes was said, of
//! the head or of main, no refusal judged the head, and main as the
//! script fetched it is past the main asked over, that is what is
//! told: a no that learnt nothing of the head would there send its
//! writer to another machine for a main that is only gone. A no said
//! beside a yes of main stands as said: main hadn't moved when the
//! script said that yes, though the head's second ask may have found
//! it so.
//!
//! Asking main is no control for a build: main raises nothing, so the
//! script builds no reader for it. A machine that builds none of the
//! checks' system is told so beside a refusal, which there learnt
//! nothing of the head either.
//!
//! Where a head brings its own `nix/counts.sh` and a waiting line that
//! rises, the script builds the head's reader, for half an hour unless
//! `MERGE_GATE_BUILD_SECONDS` says less. `ready` says ten minutes
//! where its caller said nothing, to end inside its own time, and
//! stops the ask by the bound its caller named where it named one. The
//! script reads no kept pass for `--lists`, so it is asked without
//! `MERGE_GATE_PASSED`.
//! The script judges a head by main's rule alone, so its yes of a head
//! that moves the rule or the script is no reading of that move, and
//! `ready` says so beside the yes. The rule sums what the pages hold
//! by a reader it runs from main's tree (`mycelium/nix/pages.sh`), so
//! a move of that reader is read by the yes no more than the rule's
//! is, and is said the same way: until 18 December a head that
//! loosened it was told a bare yes.
//!
//! The two lists of this repository's own that only shrink are held
//! beside it, by the rows a head changes in them (`lists/rows.rs`).

use std::cell::Cell;
use std::ffi::OsStr;
use std::io;
use std::path::Path;
use std::process::Command;

use crate::state::short;

/// The folder whose heads are asked of the counts.
const JUDGED: &str = "mycelium/";

/// The script that judges them, from the top of the tree.
const PROGRAM: &str = "mycelium/scripts/merge-gate.sh";

/// The rule the script judges by, the reader of pages that rule runs,
/// and the script: a head that moves one is judged by main's copy of
/// each, and its move by none.
const RULE: [&str; 3] = ["mycelium/nix/counts.sh", "mycelium/nix/pages.sh", PROGRAM];

/// How each line the script says of its own opens.
const OPENS: &str = "merge-gate: ";

/// How the script's line of its usage opens, which a word it doesn't
/// know ends 1 with, having judged nothing.
const USAGE: &str = "merge-gate: Name the commit by its whole sha";

/// The word that bounds the script's build of a head's reader, and
/// the seconds `ready` gives it where its caller named none.
const BOUND: (&str, u64) = ("MERGE_GATE_BUILD_SECONDS", 600);

/// The word that names a folder of kept passes, which `--lists` reads
/// none of.
const PASSES: &str = "MERGE_GATE_PASSED";

/// The program that ends one ask, and the seconds it gives it past
/// the build's bound: the minute the script gives a stopped build to
/// end, and a fetch of main beside it.
const ENDS_IT: (&str, u64) = ("timeout", 300);

/// The name the script fetches main into, and reads it by.
const FETCHED: &str = "refs/remotes/origin/main";

/// How many of the lines the script said are repeated with its last:
/// its closing line points at those above it.
const SAID: usize = 15;

/// The fewest letters of a commit's name the script writes.
const NAMED: usize = 12;

/// What one ask of the script came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// The commit keeps the counts, in the script's own lines.
    Yes(String),
    /// It ended 1 with a `line` of its own, held here: it refuses the
    /// commit, as where a count rises, and the line says why, often
    /// by the lines it said `above` it.
    Not { line: String, above: String },
    /// The script judged nothing, and how it ended.
    Nothing(String),
}

/// A no of the counts, and whether it was `judged` of the head: one
/// that wasn't learnt nothing of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct No {
    pub why: String,
    pub judged: bool,
}

/// Each line of `text` that says anything, made plain.
fn lines(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(super::plainly)
        .collect()
}

/// The last `SAID` of `lines`, each in its own marks.
fn quoted(lines: &[String]) -> String {
    lines[lines.len().saturating_sub(SAID)..]
        .iter()
        .map(|line| format!("«{line}»"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// What the script said by ending as `end`, having written `out` and,
/// on standard error, `err`.
pub fn read(end: Option<i32>, out: &str, err: &str) -> Said {
    let (wrote, said) = (lines(out), lines(err));
    let own = said.iter().rposition(|line| line.starts_with(OPENS));
    let yes = wrote.last().is_some_and(|line| line.starts_with(OPENS));
    match (end, own) {
        (Some(0), _) if yes => {
            let own: Vec<String> = wrote
                .into_iter()
                .filter(|line| line.starts_with(OPENS))
                .collect();
            Said::Yes(own[own.len().saturating_sub(SAID)..].join(" "))
        }
        (Some(1), Some(at)) if !said[at].starts_with(USAGE) => Said::Not {
            line: said[at].clone(),
            above: quoted(&said[..at]),
        },
        (end, own) => {
            let ended = end.map_or_else(|| "by a signal".to_owned(), |end| end.to_string());
            // Where the script said no line of its own, what ended it
            // did, as git does.
            let why = own.map(|at| &said[at]).or(said.last());
            let saying = why.map_or_else(String::new, |why| format!(", saying «{why}»"));
            Said::Nothing(format!("it ended {ended}{saying}"))
        }
    }
}

/// `line` with each commit's name taken out, so that a line said of
/// one commit reads as the same line said of another.
fn unnamed(line: &str) -> String {
    let mut plain = String::new();
    let mut run = String::new();
    for letter in line.chars().chain([' ']) {
        if letter.is_ascii_hexdigit() {
            run.push(letter);
            continue;
        }
        if run.len() < NAMED {
            plain.push_str(&run);
        }
        run.clear();
        plain.push(letter);
    }
    plain
}

/// Whether a change to `files` is asked of the counts.
fn asked_of(files: &[String]) -> bool {
    files.iter().any(|file| file.starts_with(JUDGED))
}

/// How an ask that was no yes ended, as it is said of `whose` commit.
fn ended(said: &Said, whose: &str) -> String {
    match said {
        Said::Yes(yes) => format!("says of {whose}: {yes}"),
        Said::Not { line, above } if above.is_empty() => {
            format!("ended 1 of {whose}, saying «{line}»")
        }
        Said::Not { line, above } => {
            format!("ended 1 of {whose}, saying «{line}», and above it {above}")
        }
        Said::Nothing(how) => format!("judged nothing of {whose} ({how})"),
    }
}

/// What is told of a yes, `said`, to the head named `head` whose
/// change is `files`: the script's lines, and where the head moves
/// the rule itself, that the yes reads nothing of that move.
fn told(said: &Said, head: &str, files: &[String]) -> String {
    let yes = format!(
        "main's copy of {PROGRAM} {}",
        ended(said, &format!("what {head} lands as"))
    );
    let moved: Vec<&str> = RULE
        .into_iter()
        .filter(|rule| files.iter().any(|file| file == rule))
        .collect();
    if moved.is_empty() {
        return yes;
    }
    format!(
        "{yes}; {head} moves {}, which the script judges it by as main holds it, so that \
         yes is no reading of the move: its keeper's reading stands for that, before it \
         merges",
        moved.join(" and ")
    )
}

/// Whether the counts let `commit`, whose change is `files`, merge
/// onto `main`, named whole: by the commit `lands` says it lands as
/// and what `ask` says the script answers of a commit, on a machine
/// that `builds` the checks' system or doesn't. What is told of a yes
/// or of an end that is no word of the head, nothing where the change
/// isn't asked, and the no where the head gets no yes (see the
/// header for which).
pub fn judged(
    commit: &str,
    main: &str,
    files: &[String],
    lands: &dyn Fn() -> Result<String, String>,
    ask: &dyn Fn(&str) -> Said,
    builds: bool,
) -> Result<Option<String>, No> {
    if !asked_of(files) {
        return Ok(None);
    }
    let head = short(commit);
    let moves = format!("{head} moves {JUDGED}, whose counts only fall");
    let lands = lands().map_err(|why| No {
        why: format!(
            "{moves}, and what it lands as couldn't be made, to ask main's copy of \
             {PROGRAM} of it: {why}"
        ),
        judged: true,
    })?;
    let mut of_head = ask(&lands);
    if matches!(of_head, Said::Yes(_)) {
        return Ok(Some(told(&of_head, head, files)));
    }
    let mut of_main = ask(main);
    // One fetch that failed makes the two differ in these ways, so the
    // one that judged nothing is asked once more; a head that judged
    // nothing beside main's own line is asked again as well.
    match (&of_head, &of_main) {
        (Said::Nothing(_), Said::Yes(_) | Said::Not { .. }) => of_head = ask(&lands),
        (Said::Not { .. }, Said::Nothing(_)) => of_main = ask(main),
        _ => {}
    }
    let headed = ended(&of_head, &format!("what {head} lands as"));
    let no = |judged: bool, rest: &str| {
        Err(No {
            why: format!("{moves}, and main's copy of {PROGRAM} {headed}, {rest}"),
            judged,
        })
    };
    let nothing = |rest: &str| Ok(Some(format!("main's copy of {PROGRAM} {headed}, {rest}")));
    match (&of_head, &of_main) {
        (Said::Yes(_), _) => Ok(Some(told(&of_head, head, files))),
        (Said::Not { .. }, Said::Yes(_)) if builds => no(
            true,
            "where it says yes of main itself, so that is of the head's change: mend what \
             it names",
        ),
        (Said::Not { .. }, Said::Yes(_)) => no(
            false,
            "where it says yes of main itself, so that is of the head's change: mend what \
             it names; this machine builds none of the checks' system, so where it names a \
             build, ask from a machine that does",
        ),
        (Said::Not { line, .. }, Said::Not { line: mains, .. })
            if unnamed(line) == unnamed(mains) =>
        {
            nothing(
                "and ends on the same line of main itself, so that is main's own and no \
                 word of the head's change: the counts hold nothing until main is mended: \
                 say so where it lands",
            )
        }
        (Said::Not { .. }, Said::Not { line: mains, .. }) => no(
            true,
            &format!(
                "where of main itself it ends 1 on another line, «{mains}», so the head's \
                 line is of its change: mend what it names"
            ),
        ),
        (Said::Not { .. }, Said::Nothing(how)) => no(
            false,
            &format!(
                "and twice judged nothing of main itself ({how}), so whose that line is \
                 is unjudged: ask once more"
            ),
        ),
        (Said::Nothing(_), Said::Yes(_)) => no(
            false,
            "twice, where it says yes of main itself: nothing is judged of the head, so \
             ask once more, and where it ends so again, the head's change is what ends it",
        ),
        (Said::Nothing(_), mains @ Said::Not { .. }) => no(
            false,
            &format!(
                "twice, where it {}: nothing is judged of the head, and main's own line is \
                 no yes of it, so ask once more, from another machine where this one can't judge \
                 it: the script's last line of it, where it said one, names what was missing \
                 and whose that is to mend",
                ended(mains, "main itself")
            ),
        ),
        (Said::Nothing(_), of_main) => nothing(&format!(
            "and {}, so that is no word of the head's change: the counts are unjudged \
             here and hold nothing: say so where it lands",
            ended(of_main, "main itself")
        )),
    }
}

/// [`judged`], of a main that may move while it is asked, `moved`
/// saying the main the script fetched where that is past `main`. A
/// yes of the head stands as told, since the script says it only of a
/// commit that holds main as it fetched it, and so does a refusal
/// that judged the head, or one said beside a yes of main. What else
/// is told, that nothing is held or a no that learnt nothing of the
/// head, is told as said of a main that moved where it did, and
/// never as main's own red (see the header): such a no would send
/// the writer to another machine for a main that is only gone.
pub fn over(
    commit: &str,
    main: &str,
    files: &[String],
    lands: &dyn Fn() -> Result<String, String>,
    ask: &dyn Fn(&str) -> Said,
    moved: &dyn Fn() -> Option<String>,
    builds: bool,
) -> Result<Option<String>, No> {
    let kept = Cell::new(false);
    let told = judged(
        commit,
        main,
        files,
        lands,
        &|sha| {
            let said = ask(sha);
            // A yes of main makes no `Ok`: beside it the head is
            // refused or was judged of nothing. It keeps that no as
            // said, though, where main moved (see the header).
            kept.set(kept.get() || matches!(said, Said::Yes(_)));
            said
        },
        builds,
    );
    let unjudged = matches!(told, Ok(Some(_)) | Err(No { judged: false, .. }));
    if kept.get() || !unjudged {
        return told;
    }
    // Nothing was judged of the head's counts, whether or not it is
    // let by: no yes of this weighing stands past a move of main,
    // which has them asked again (`weighed/apart.rs`).
    super::weighed::apart::leant("the counts mycelium/ holds to");
    let Some(newer) = moved() else {
        return told;
    };
    Ok(Some(format!(
        "main's copy of {PROGRAM} was asked of what {} lands as on main as it was, {}, and \
         main has since moved to {}, which the script judges by, so what it said is of a \
         main that is gone and holds nothing: the counts are asked again where the head is \
         weighed at the newer main",
        short(commit),
        short(main),
        short(&newer)
    )))
}

/// Whether `set`, what the bound's word holds, bounds the build: a
/// word set to nothing leaves the script its own half hour.
fn bounded(set: Option<&OsStr>) -> bool {
    set.is_some_and(|seconds| !seconds.is_empty())
}

/// The seconds one ask is given where the bound's word holds `set`:
/// `ENDS_IT`'s past the bound its caller named, or past `ready`'s own
/// where it named none. A word that isn't digits alone, the first of
/// them above 0, is no count to the script, which refuses it before
/// it builds, so `ready`'s own stands there too. An ask of main itself
/// is given `ready`'s own whatever is set, since the script builds
/// only for a head that raises a count, which main doesn't of itself.
fn limit(set: Option<&OsStr>) -> u64 {
    set.and_then(OsStr::to_str)
        .filter(|seconds| {
            !seconds.starts_with('0') && seconds.bytes().all(|digit| digit.is_ascii_digit())
        })
        .and_then(|seconds| seconds.parse().ok())
        .unwrap_or(BOUND.1)
        .saturating_add(ENDS_IT.1)
}

/// The call of the script `gate` on the commit `sha`, run in `folder`:
/// with no word of kept passes, with git asking nothing of a person,
/// with `ready`'s bound on the build unless its caller `bounded` it,
/// and ended by `ENDS_IT`'s program past the seconds `limited` holds,
/// where it holds any.
fn call(gate: &str, folder: &Path, sha: &str, bounded: bool, limited: Option<u64>) -> Command {
    let mut bash = match limited {
        Some(seconds) => {
            let mut ends_it = Command::new(ENDS_IT.0);
            ends_it.args(["-k", "5", &seconds.to_string(), "bash"]);
            ends_it
        }
        None => Command::new("bash"),
    };
    bash.args(["-c", gate, "merge-gate.sh", "--lists", sha])
        .current_dir(folder)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env_remove(PASSES);
    if !bounded {
        bash.env(BOUND.0, BOUND.1.to_string());
    }
    bash
}

/// What main's copy of the script, `main` being main, says of the
/// commit `sha`, said here as `whose`, run in the crate's folder of
/// the checkout at `repo`.
fn asked(repo: &Path, main: &str, sha: &str, whose: &str) -> Said {
    let gate = match crate::git_at(repo, &["show", &format!("{main}:{PROGRAM}")]) {
        Ok(gate) => gate,
        Err(why) => return Said::Nothing(format!("git couldn't show main's copy: {why}")),
    };
    let top = match crate::git_at(repo, &["rev-parse", "--show-toplevel"]) {
        Ok(top) => top,
        Err(why) => return Said::Nothing(format!("the checkout's top couldn't be told: {why}")),
    };
    let folder = Path::new(&top).join(JUDGED);
    if !folder.is_dir() {
        return Said::Nothing(format!(
            "the checkout at {top} holds no {JUDGED} to run it in"
        ));
    }
    let set = std::env::var_os(BOUND.0);
    let bounded = bounded(set.as_deref());
    let limit = limit(set.as_deref().filter(|_| sha != main));
    eprintln!(
        "merge-net: asking main's copy of {PROGRAM} whether {whose} keeps the counts, \
         stopped where it isn't done within {limit} seconds"
    );
    let ran = match call(&gate, &folder, sha, bounded, Some(limit)).output() {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            eprintln!(
                "merge-net: this machine has no `{}` to end it, so it runs with no limit",
                ENDS_IT.0
            );
            call(&gate, &folder, sha, bounded, None).output()
        }
        ran => ran,
    };
    match ran {
        // `timeout` ends 124 where it stopped what it ran.
        Ok(ran) if ran.status.code() == Some(124) => Said::Nothing(format!(
            "it wasn't done within {limit} seconds and was stopped"
        )),
        Ok(ran) => read(
            ran.status.code(),
            &String::from_utf8_lossy(&ran.stdout),
            &String::from_utf8_lossy(&ran.stderr),
        ),
        Err(error) => Said::Nothing(format!("bash didn't run it: {error}")),
    }
}

/// The main the script fetched in the repository at `repo`, where that
/// holds `main` and is past it. A repository that holds no such name,
/// or one whose main there doesn't hold `main`, was asked over a main
/// of its own, which nothing moved. This words what is told and
/// judges nothing: whether a yes may be said over `main` is read from
/// origin itself (`stands.rs`).
fn moved(repo: &Path, main: &str) -> Option<String> {
    let fetched = format!("{FETCHED}^{{commit}}");
    let now = crate::git_at(repo, &["rev-parse", "--verify", "--quiet", &fetched]).ok()?;
    let holds = || crate::git_at(repo, &["merge-base", "--is-ancestor", main, &now]).is_ok();
    (now != main && holds()).then_some(now)
}

/// [`over`], by what git and main's copy of the script say in the
/// repository at `repo`. A no that learnt nothing of the head is
/// marked so (`stands.rs`).
pub fn here(
    repo: &Path,
    commit: &str,
    main: &str,
    files: &[String],
) -> Result<Option<String>, String> {
    if !asked_of(files) {
        return Ok(None);
    }
    // The script takes a commit by its whole name alone.
    let whole = crate::git_at(
        repo,
        &["rev-parse", "--verify", &format!("{main}^{{commit}}")],
    )?;
    let head = short(commit);
    over(
        commit,
        &whole,
        files,
        &|| super::merged::lands_as(repo, main, commit),
        &|sha| {
            let judged = if sha == whole {
                "main itself".to_owned()
            } else {
                format!("what {head} lands as")
            };
            asked(repo, &whole, sha, &judged)
        },
        &|| moved(repo, &whole),
        super::merged::builds_here(),
    )
    .map_err(|no| {
        if no.judged {
            no.why
        } else {
            super::stands::unjudged(no.why)
        }
    })
}

pub mod rows;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod unjudged;
