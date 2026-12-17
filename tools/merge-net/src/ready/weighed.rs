//! A weighing that passed stands while main moves apart from it.
//!
//! Where a head's pass is stale, `ready` builds the checks that pass
//! named at what the head lands as (`overlap.rs`), and weighed again
//! from nothing each time main moved before its yes (`stands.rs`). On
//! 8 December a change to this crate was weighed three times in one
//! ask, five minutes each for the same 29 checks, and told to ask
//! again; the ask after it was weighed twice more. Main moved every
//! few minutes that night, in modules none of those checks read. A
//! writer's own change stood behind every other writer's merge: a
//! queue by another name.
//!
//! So a weighing that passes is kept: the main it was made at, the
//! checks it built, the program that built them, and what one means
//! (`MEANS`). At a later main,
//! in the same ask or the next, it is a pass made at that main, and
//! is asked what any pass is (`earlier/mod.rs`): whether main has
//! since moved a file the change moved, one naming a path either took
//! away, one in a crate the change's crates are in, read or are read
//! by, or what judges a list file one of them moved. It is asked one
//! thing more: whether main moved a lock or the flake's own file,
//! which every check's derivation is read from, the own lock of one
//! crate apart, which is that crate's file (`own.rs`). Where main
//! moved none
//! of these, only the named checks the weighing didn't build are
//! built, beside those that judge the whole tree.
//!
//! It was asked more than that at first: any nix file, and any file
//! no crate holds but Markdown, ended its say, since nix may read
//! those for checks no crate's reach names. That left it speaking
//! for almost no move of main's. Later on 8 December one ask built
//! the same 28 checks three times in 7 min 15 s: main had moved two
//! check descriptions and a module's nix file, and then five QML
//! files, and those checks read none of them. A gate's pass stands
//! through such moves, and a weighing made at a later main than that
//! pass is no weaker than it.
//!
//! So what it trusts is what every pass is trusted for, and no more:
//! a file outside the crates beside the change's, a nix file among
//! them, that another module's check reads through nix, a file no
//! crate holds, and Markdown a check reads as data, move on main and
//! leave it speaking, as they leave a gate's pass standing. A check
//! main has added since the weighing isn't built either. The checks
//! that judge the whole tree are built at every merge, and the net
//! checks main after each, telling whoever merged since its last
//! pass.
//!
//! Until late on 8 December a weighing spoke only to the program
//! that kept it. Main's merge-net moved eight times in two hours
//! that evening, and each move handed every writer's ask to a new
//! program that heard none: one head's 168 checks were built three
//! times over 43 minutes, each time at a main that had moved nothing
//! they read. What a weighing says is nix's, that these checks
//! passed at that merge, and the judging of main's moves since is
//! the asker's own each time; so any merge-net hears one that means
//! what it means by one.
//!
//! The first take of this compared the files that left the pass stale
//! at the two mains, and asked git of them by name from the folder
//! `ready` was asked in. Its round, read after it merged, found it
//! said yes below the checkout's top whatever main moved, counted a
//! check main added since as built, and let main move again what
//! judges a list file the change added.
//!
//! The names kept are those asked for, so a weighing whose merge
//! lacked one of them (`merged.rs`) is not kept: the check comes back
//! by a nix file moving, which no longer ends a weighing's say, and
//! nothing would have built it over main's moves.
//!
//! Whether a VM test's pass carries to the merge is still asked at
//! each main (`carried.rs`): what builds a machine is wider than a
//! crate's reads.
//!
//! On 9 December the desktop's writer said what recurs for it: main
//! moving while a head is weighed. One ask ran 812 seconds, weighing
//! its checks twice, since another writer's merge to three of the QML
//! files it moved landed while the first weighing ran. The second
//! weighing is a wait behind that merge, a queue again. The two
//! changes merge with no conflict, each passed, the checks that judge
//! the whole tree are built at what they make together, and main's
//! own run after the merge reads the rest. So a weighing stands
//! through what main moved since it began, until ten minutes after
//! it is kept (`FRESH_FOR`), where all of that which reaches the
//! change is files both moved that no build compiles. What is tied
//! to a build is weighed again whatever its age: a file in a crate
//! or of Rust or C source, a lock but a far crate's own, the flake's
//! own file and what
//! judges a list file; and so is a file naming a path the other side
//! took away, a break git shows already. Code that doesn't build
//! with the change doesn't build at all, and one such crate is the
//! program every ask is handed to. Each weighing heard this way is
//! kept as a line of `through.jsonl` beside the weighings, so they
//! can be counted and a red main traced to one.
//!
//! Later that day the gate's own pass was given the same say, for as
//! long as a VM test's pass stands at a head behind main (`pass.rs`):
//! where it stands, none of the checks it named is built at all.

use std::cell::RefCell;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate_reach::Crates;
use serde_json::{Value, json};

use super::overlap::Here;
use crate::apart::MODULE_LISTS;
use crate::state::{State, now, short};

pub(super) mod apart;
mod own;
mod pass;

/// How long a weighing speaks, in seconds: a day. Each main it stands
/// at steps over more that no file's name shows, and one left longer
/// is of a head that merged or was given up.
const KEPT_FOR: u64 = 24 * 60 * 60;

/// How many of the files main moved a line names.
const NAMED: usize = 3;

thread_local! {
    /// The weighing this thread's ask makes now: the state folder it
    /// is kept under and the program that makes it.
    static IN_HAND: RefCell<Option<(PathBuf, String)>> = const { RefCell::new(None) };
}

/// What a weighing kept by this program means: each check it names
/// was built at what its head landed on its main as, and passed, none
/// passed over. One that says no number is read as meaning 1: until
/// late on 8 December a keeper named checks the merge lacked too, and
/// such a record doesn't say which keeper it had. A change to what
/// one vouches for takes the next number, and so does a mend of a
/// keeper that kept what it shouldn't have, a revert of one included:
/// no program tells a faulty keeper's records from the rest any
/// more, so only the number silences them.
const MEANS: u64 = 2;

/// How long after it is kept a weighing stands through what main
/// has moved since it began that reaches the change, in seconds: ten
/// minutes, the time to make a merge once the yes is said. So what it
/// stands through is a weighing's own length of main's moves and ten
/// minutes more. What it gives a writer: its change isn't weighed a
/// second time behind another writer's merge that landed while the
/// first weighing ran. What it costs: a break the two make together
/// is met by main's own run after the merge, and whoever landed
/// second mends it.
const FRESH_FOR: u64 = 10 * 60;

/// The endings of source a build compiles wherever it lies: Rust and
/// C. The tree builds single files of each with no crate around
/// them, and two edits to one that merge clean can fail to compile.
const COMPILED: [&str; 6] = ["rs", "c", "h", "cc", "cpp", "hpp"];

/// What main moved that reaches a change: the `files`, and whether
/// any is `tied` to a build, or to a break git shows already: one in
/// a crate or of compiled source, a lock but a far crate's own, the
/// flake's own file, what
/// judges a list file, or one naming a path the other side took away.
#[derive(Debug, PartialEq)]
struct Reached {
    files: Vec<String>,
    tied: bool,
}

/// A weighing that passed: the checks `built` passed at what its head
/// lands on `main` as, built by `program` at `at` seconds since the
/// epoch, and `means` what its keeper meant by one.
#[derive(Debug, PartialEq)]
struct Weighing {
    main: String,
    built: Vec<String>,
    program: String,
    at: u64,
    means: u64,
}

/// What a kept weighing is asked before it speaks: the program asking,
/// where git names it; the time; what main has moved since the main
/// it is given that reaches the change; where each line is said; and
/// where a weighing heard through what main moved is kept, given the
/// main it was made at and what main moved; and the gate's own pass,
/// where it stands at this main with none of its checks built
/// (`pass.rs`), asked only where no weighing speaks.
struct Asks<'a> {
    program: Option<&'a str>,
    now: u64,
    reached: &'a dyn Fn(&str) -> Result<Reached, String>,
    say: &'a dyn Fn(&str),
    through: &'a dyn Fn(&str, &str),
    pass: &'a dyn Fn() -> Option<pass::Stood>,
}

/// Whether `name` is a commit's whole name as git writes one.
fn names_a_commit(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Where the weighing of `commit` is kept under the state folder
/// `root`: none for a name that is no commit's.
fn file(root: &Path, commit: &str) -> Option<PathBuf> {
    names_a_commit(commit).then(|| root.join("weighed").join(commit))
}

/// The weighing of `commit` kept under `root`, if one is.
fn kept(root: &Path, commit: &str) -> Option<Weighing> {
    let file = file(root, commit)?;
    // Only a plain file is read: a link would be followed, and a pipe
    // waited on.
    if !fs::symlink_metadata(&file).is_ok_and(|kind| kind.is_file()) {
        return None;
    }
    // A file that doesn't read as a weighing says none was kept: the
    // head's checks are built.
    let text = fs::read_to_string(file).ok()?;
    let kept: Value = serde_json::from_str(&text).ok()?;
    let built = kept["built"].as_array()?.iter();
    let built = built.map(|check| check.as_str().map(str::to_owned));
    let main = kept["main"].as_str()?;
    Some(Weighing {
        // It is handed to git, and said.
        main: names_a_commit(main).then(|| main.to_owned())?,
        built: built.collect::<Option<Vec<String>>>()?,
        program: kept["program"].as_str()?.to_owned(),
        at: kept["at"].as_u64()?,
        means: kept["means"].as_u64().unwrap_or(1),
    })
}

/// Keep `weighing` as `commit`'s under `root`, whole, and forget those
/// dated more than [`KEPT_FOR`] from it, either way.
fn keep(root: &Path, commit: &str, weighing: &Weighing) -> Result<(), String> {
    let Some(file) = file(root, commit) else {
        return Ok(());
    };
    let folder = root.join("weighed");
    fs::create_dir_all(&folder).map_err(|error| format!("making {}: {error}", folder.display()))?;
    let line = json!({
        "main": weighing.main, "built": weighing.built, "program": weighing.program,
        "at": weighing.at, "means": weighing.means,
    });
    crate::whole::write(&file, &format!("{line}\n"))?;
    forget_old(&folder, weighing.at);
    Ok(())
}

/// Remove each weighing in `folder` dated more than [`KEPT_FOR`] from
/// `now`, before or after: a keeper whose own clock is a day out
/// forgets the rest, which costs their builds again. A file that
/// holds no time is left: another ask may be writing it.
fn forget_old(folder: &Path, now: u64) {
    super::carried::forget(folder, &|kept| {
        let kept = serde_json::from_str::<Value>(kept).ok();
        let at = kept.and_then(|kept| kept["at"].as_u64());
        // One dated a day ahead was kept by a clock since set right.
        at.is_some_and(|at| at.abs_diff(now) > KEPT_FOR)
    });
}

/// The files main moved from `from` to `main`, in the repository
/// `repo` is in, that reach `commit`'s change as a pass made at `from`
/// is judged by, each once; with them the flake's own file and each
/// lock but one crate's own (`own.rs`), and whether any of
/// them is in a crate or is one of those. An
/// error where git doesn't
/// say, as of a `from` that `main` doesn't come after, or of crates
/// it couldn't read.
///
/// Files are named from the repository's top wherever `repo` is in
/// it: git is handed no path.
fn reached_since(repo: &Path, commit: &str, main: &str, from: &str) -> Result<Reached, String> {
    crate::git_at(repo, &["merge-base", "--is-ancestor", from, main])
        .map_err(|_| format!("{} doesn't come after {}", short(main), short(from)))?;
    let branched = crate::git_at(repo, &["merge-base", main, commit])?;
    let files = crate::touched_in(repo, &branched, commit)?;
    let renamed = super::gone_in(repo, &branched, commit)?;
    let since = crate::touched_in(repo, from, main)?;
    let taken_away = super::gone_in(repo, from, main)?;
    // A file a commit lacks holds nothing there; one git couldn't
    // show is no empty file, and ends the weighing's say.
    let unshown = RefCell::new(None);
    let at = |rev: &str, file: &str| {
        super::text_at(repo, rev, file).unwrap_or_else(|why| {
            unshown.borrow_mut().get_or_insert(why);
            String::new()
        })
    };
    let (at_head, at_main) = (|file: &str| at(commit, file), |file: &str| at(main, file));
    let branch = super::Side {
        changed: &files,
        gone: &renamed,
        text: &at_head,
    };
    let mains = super::Side {
        changed: &since,
        gone: &taken_away,
        text: &at_main,
    };
    // Both sides' edits to one file are never read as standing apart
    // here: the weighing was made with main's side of them as it was.
    let mut reached = super::shared(&branch, &mains);
    // A break git shows already, whatever kind of file names the path.
    let names_gone = !super::names_gone(&branch, &mains).is_empty();
    if let Some(why) = unshown.take() {
        return Err(why);
    }
    // Crates git couldn't read are no tree without crates. Main's are
    // read beside the head's: a crate main added since that reads the
    // change's isn't in the head's own tree.
    let (own, mains) = (Crates::read(repo, commit)?, Crates::read(repo, main)?);
    let judged = quarantine_list::judged_anew(&files, &since).cloned();
    let more = own.beside_in_either(&mains, &files, &since);
    // Every check's derivation is read from the flake's own file and
    // its lock, and a crate's from a lock: no crate's reach says so.
    // Nor does one say which checks read a list of modules the flake
    // reads from beside it, lines of that file until 17 December.
    // One crate's own lock is that crate's file, and `more` holds it
    // where the crate is beside the change's (`own.rs`).
    let manifest = |file: &str| super::text_at(repo, main, file).ok();
    let unheld = since.iter().filter(|file| {
        let kind = Path::new(file).extension();
        let lock = kind.is_some_and(|kind| kind.eq_ignore_ascii_case("lock"));
        let flakes = file.as_str() == "flake.nix" || MODULE_LISTS.contains(&file.as_str());
        flakes || (lock && !own::one_crates(file, &manifest))
    });
    let unheld: Vec<String> = unheld.cloned().collect();
    // A file both moved that a crate holds is among `more`.
    let compiled = reached.iter().any(|file| {
        let kind = Path::new(file).extension().and_then(|kind| kind.to_str());
        kind.is_some_and(|kind| COMPILED.contains(&kind))
    });
    let built_with = compiled || !more.is_empty() || !unheld.is_empty();
    let tied = built_with || names_gone || judged.is_some();
    for file in more.into_iter().chain(judged).chain(unheld) {
        if !reached.contains(&file) {
            reached.push(file);
        }
    }
    Ok(Reached {
        files: reached,
        tied,
    })
}

/// Whether `kept` speaks for its head as `asks` finds things, or why
/// it doesn't. It speaks where it means what this program means by
/// one, whichever merge-net kept it, it was kept within [`KEPT_FOR`],
/// and main has since moved nothing that reaches the change; and it
/// speaks, naming what main moved, where it was kept no more than
/// [`FRESH_FOR`] ago and none of that is tied to a build.
fn speaks(kept: &Weighing, asks: &Asks) -> Result<Option<String>, String> {
    if kept.means != MEANS {
        return Err("the merge-net that kept it meant otherwise by one".to_owned());
    }
    // One dated a day ahead was kept by a clock since set right, and
    // would speak for as long again.
    if asks.now.abs_diff(kept.at) > KEPT_FOR {
        return Err("it was kept more than a day ago, or is dated a day ahead".to_owned());
    }
    let reached = (asks.reached)(&kept.main).map_err(|why| {
        format!(
            "git didn't say what main has moved since: {}",
            super::plainly(&why)
        )
    })?;
    if reached.files.is_empty() {
        return Ok(None);
    }
    let moved = named(&reached.files);
    if reached.tied {
        return Err(format!("main has since moved {moved}"));
    }
    // One dated ahead, as by a clock since set back, was weighed at
    // no time this clock counts from: it would turn fresh later.
    let age = asks.now.checked_sub(kept.at);
    if age.is_some_and(|age| age <= FRESH_FOR) {
        return Ok(Some(moved));
    }
    Err(format!(
        "main has since moved {moved}, and it wasn't weighed within the last {} minutes",
        FRESH_FOR / 60
    ))
}

/// The first [`NAMED`] of `files` and how many more there are, as a
/// line says what main moved.
fn named(files: &[String]) -> String {
    let named = files.iter().take(NAMED).map(String::as_str);
    let named: Vec<&str> = named.collect();
    let more = match files.len().saturating_sub(NAMED) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    // A path is the tree's own text.
    format!("{}{more}", super::plainly(&named.join(", ")))
}

/// What a line of `through.jsonl` kept under the word `on` is, as
/// it is named where one couldn't be kept: the file holds three
/// kinds, and only the first is a weighing or a pass heard through.
fn kept_as(on: &str) -> &'static str {
    match on {
        on if on.starts_with(apart::YES) => "a yes that stood past a move of main",
        on if on.starts_with("met-") => "a move of main that met the harness's gate",
        _ => "a weighing heard through what main moved",
    }
}

/// Keep that the head `commit` was heard at `main` on a weighing made
/// at `on.0`, or on its gate's pass where `on.1` says so, made on
/// that main, main having since moved `moved`, as a line of
/// `through.jsonl` under `root` dated `at`: so each can be counted,
/// and a red main traced to one. A yes that stood past that move,
/// and a move that met the harness's gate, are lines of it too, each
/// under a word of its own (`apart.rs`). One that can't be kept is
/// said as the kind it was, and the answer stands either way.
fn heard_through(
    root: &Path,
    (commit, main): (&str, &str),
    (weighed_at, on): (&str, &str),
    moved: &str,
    at: u64,
) {
    let line = json!({
        "at": at, "head": commit, "main": main, "weighed_at": weighed_at, "moved": moved,
        "on": on,
    });
    let file = root.join("through.jsonl");
    let added = fs::create_dir_all(root)
        .and_then(|()| fs::OpenOptions::new().create(true).append(true).open(&file))
        .and_then(|mut file| writeln!(file, "{line}"));
    if let Err(why) = added {
        eprintln!(
            "merge-net: {} wasn't kept in {}: {why}; the answer here stands all the same",
            kept_as(on),
            file.display()
        );
    }
}

/// Whether the head `here` says may merge, `stands` saying where it
/// stands against main: `built.0`, the checks its pass named with
/// `built.1` of them added by main since, are built at what it lands
/// as, but for those a weighing kept of it built that still speaks.
pub fn merges(
    here: &Here,
    stands: &str,
    files: &[String],
    built: (Vec<String>, usize),
) -> ExitCode {
    let (named, added) = built;
    let passes = [here.commit, here.checked];
    let said = super::overlap::said(stands, here.checked, here.shared, (named.len(), added));
    let program = super::built::program();
    let reached = |from: &str| reached_since(Path::new("."), here.commit, here.main, from);
    let root = State::from_env().root;
    let heads = (here.commit, here.main);
    let through = |weighed_at: &str, moved: &str| {
        heard_through(&root, heads, (weighed_at, "weighing"), moved, now());
    };
    // A pass that stands is used at once, so it is kept as heard
    // here, and why one doesn't is said here.
    let pass = || match pass::at(Path::new("."), &root, here, stands, now()) {
        Ok(stood) => {
            heard_through(&root, heads, (&stood.base, "pass"), &stood.moved, now());
            Some(stood)
        }
        Err(why) => {
            eprintln!("merge-net: the checks that pass named are built at the merge: {why}");
            None
        }
    };
    let asks = Asks {
        program: program.as_deref(),
        now: now(),
        reached: &reached,
        say: &|line| eprintln!("merge-net: {line}"),
        through: &through,
        pass: &pass,
    };
    let weigh = |named: &[String], said: &str| {
        crate::may_merge_with(here.commit, here.main, &passes, files, named, said)
    };
    merges_by(&root, here.commit, (&named, &said), &asks, &weigh)
}

/// [`merges`], of the head `commit`, its weighing kept under `root`:
/// `weigh` is given the checks to build beside those that judge the
/// whole tree, those of `built.0` no weighing that speaks built, and
/// the line a yes says, `built.1`.
fn merges_by(
    root: &Path,
    commit: &str,
    built: (&[String], &str),
    asks: &Asks,
    weigh: &dyn Fn(&[String], &str) -> ExitCode,
) -> ExitCode {
    let (named, said) = built;
    let mut again = None;
    if let Some(kept) = kept(root, commit) {
        let (head, at) = (short(commit), short(&kept.main));
        match speaks(&kept, asks) {
            Ok(moved) => {
                let unbuilt = |check: &&String| !kept.built.contains(check);
                let rest: Vec<String> = named.iter().filter(unbuilt).cloned().collect();
                let but = match rest.len() {
                    0 => String::new(),
                    rest => format!(", but for {rest} it didn't build"),
                };
                let minutes = FRESH_FOR / 60;
                let (line, said) = match moved {
                    None => (
                        format!(
                            "the checks that pass named were built at what {head} landed on \
                             {at} as, and origin's main has since moved nothing that reaches \
                             the change, so they aren't built again{but}"
                        ),
                        format!(
                            "{said}; they were built where it landed on {at}{but}, and main \
                             has moved nothing that reaches the change since"
                        ),
                    ),
                    Some(moved) => {
                        (asks.through)(&kept.main, &moved);
                        (
                            format!(
                                "the checks that pass named were built at what {head} landed on \
                             {at} as no more than {minutes} minutes ago; origin's main has \
                             since moved {moved}, which the change moved too and no build \
                             compiles, so they aren't built again{but}, and main's own run \
                             after the merge reads what the two make together"
                            ),
                            format!(
                                "{said}; they were built where it landed on {at} no more than \
                             {minutes} minutes ago and not again at this main{but}, and \
                             what main has moved since, {moved}, is left to main's own \
                             run after the merge"
                            ),
                        )
                    }
                };
                (asks.say)(&line);
                return weigh(&rest, &said);
            }
            Err(why) => {
                again = Some(format!(
                    "the checks built at what {head} landed on {at} as are built again: {why}"
                ));
            }
        }
    }
    // A weighing that speaks no more leaves the gate's own pass, which
    // stands through more of main's moves and for longer.
    if let Some(stood) = (asks.pass)() {
        (asks.say)(&stood.line);
        return weigh(&[], &stood.said);
    }
    if let Some(again) = again {
        (asks.say)(&again);
    }
    // A program git doesn't name keeps nothing: a weighing names its
    // keeper, so one that kept wrongly can be told from the rest.
    IN_HAND.set(
        asks.program
            .map(|program| (root.to_owned(), program.to_owned())),
    );
    let answer = weigh(named, said);
    IN_HAND.set(None);
    answer
}

/// Keep nothing of the weighing this thread's ask has in hand: its
/// merge lacked a check asked for.
pub fn keeps_none() {
    IN_HAND.set(None);
}

/// Keep that the checks `built` passed at what `commit` lands on
/// `main` as: nothing where this thread's ask builds no pass's checks.
pub fn passed(commit: &str, main: &str, built: &[String]) {
    passed_at(commit, main, built, now());
}

/// [`passed`], as of `at`.
fn passed_at(commit: &str, main: &str, built: &[String], at: u64) {
    let Some((root, program)) = IN_HAND.with_borrow(Clone::clone) else {
        return;
    };
    let weighing = Weighing {
        main: main.to_owned(),
        built: built.to_vec(),
        program,
        at,
        means: MEANS,
    };
    if let Err(why) = keep(&root, commit, &weighing) {
        eprintln!(
            "merge-net: this weighing couldn't be kept, so the next builds its checks again: \
             {why}"
        );
    }
}

/// What `weigh` answers each ask of `head`, a commit in the repository
/// at `repo`, at each of `mains` in turn, its weighing kept under
/// `root` and asked of git itself: how a case of `ready/merged.rs`
/// has its own build weigh inside this, as an ask does.
#[cfg(test)]
pub(super) fn asked_at(
    (root, repo): (&Path, &Path),
    head: &str,
    mains: &[&str],
    named: &[String],
    weigh: &dyn Fn(&str, &[String]) -> ExitCode,
) -> Vec<ExitCode> {
    let asked = |main: &&str| {
        let asks = Asks {
            program: Some("a-program"),
            // The clock a pass is kept by.
            now: now(),
            reached: &|from| reached_since(repo, head, main, from),
            say: &|_| {},
            through: &|_, _| {},
            pass: &|| None,
        };
        merges_by(root, head, (named, "yes"), &asks, &|named, _| {
            weigh(main, named)
        })
    };
    mains.iter().map(asked).collect()
}

#[cfg(test)]
mod tests;
