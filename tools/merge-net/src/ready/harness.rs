//! A head that moves the agent harness's folder merges on the
//! harness's own gate, passed at that head.
//!
//! The harness comes into this repository under `harness/` with a
//! gate of its own, `harness/scripts/merge-gate.sh`, which runs the
//! harness's programs from that folder with its packages installed
//! there. Few of this repository's checks build from the folder: the
//! fence program's and the reader of sessions' logs', from the copy
//! `modules/pi/fence-run/harness.nix` lays of a part of it. A head
//! moving that part is named them by changed-checks, and builds the
//! ordinary ones before it merges; of the VM tests among them `ready`
//! asks no pass, and the net runs them after. Of the rest of the folder
//! changed-checks names only checks that read the whole tree
//! (`tools/merge-net/harness-gate.txt`), which run none of its
//! programs, so a head moving it would merge with the harness's own
//! tests unrun, and the gate would be kept only by a writer
//! remembering it.
//!
//! The gate leaves what mycelium's writers' gate does (`writers.rs`),
//! in the folder its `HARNESS_GATE_OUT` named: `gate-HEAD8.log`, whose
//! line `head FULLSHA base SHA tip none` names the head whole and
//! whose last `rc=N` is that run's own end. A pass is held to all of
//! it, and to nothing of the `rc.txt` beside it, which is the
//! folder's last run's whatever its head. The gate writes a log only
//! on a pass and clears what an earlier run left as it begins, so a
//! run that failed leaves no log: what `rc.txt` says is then told
//! beside the refusal, as the folder's last run's end.
//!
//! Three things differ. The folder lies where the run named it, on
//! the machine that ran the gate, or is a kept run's `out` carried
//! back (`harness/scripts/hgate-run.sh`), and is read the same.
//! The machine the gate ran on is not asked for.
//! The gate that runs is main's copy, called from a tree at origin's
//! main inside the head's harness folder, but its log names no copy,
//! so no line of it is held to main's. And the base the run named is
//! read, which is origin's main as the run's last step read it, or,
//! of a run main moved under, as its whole gate began: where main's
//! `harness` is no longer that base's, the pass is over a harness main
//! no longer has, and is refused, and a run at the same head names
//! the newer main. One such pass stands: a head's made early, over an
//! older main, once main holds what lay under the head
//! (`harness/stacked.rs`).
//!
//! The gate runs the head's folder as it stands and merges nothing,
//! so a head behind a main that moved `harness/` after the head left
//! it would land a folder git made of the two, which no gate ran.
//! Where the commit the head left main at has another `harness` than
//! main's, no pass at that head lets it by alone. It merges where a
//! kept run weighed the folder git makes of the two by main's rules
//! as well (`harness/merged.rs`), and its pass is then read over
//! whichever base it named that main holds. With no such run it is refused before
//! any pass is read, and told to be made again on main.
//!
//! A kept run told a main to join the head with gates what git makes
//! of the two instead, and a folder holding its `join.txt` is read as
//! that join's pass in the head's place, with nothing pushed by the
//! head's writer (`harness/join.rs`).
//!
//! The two gates leave files of the same names, so the log is held to
//! the line the harness's gate alone writes of what it judged. A
//! folder the writers' gate left, or one both gates were pointed at,
//! is so no pass of this one, and the writers' reading refuses a log
//! holding that line as no run of its gate's.
//!
//! What asks for the gate is a path under `harness/`. Three more its
//! keeper named when the folder was brought in can have no pass, since
//! the gate refuses each before it judges anything, so `ready` refuses
//! them outright and names no gate: an entry at the top named as the
//! folder is but for case, an entry at the top named `node_modules` in
//! any case, and a `.gitattributes` at the top in any case. The first
//! two never land. The third is judged by neither gate, which read the
//! folder's tree and not what an attribute above it does to its files
//! at checkout, and lands only by an owner's hand.
//!
//! Nothing signs the folder. It keeps a writer from forgetting the
//! gate, not from writing the log by hand.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::writers::{Left, left_in, own_run};
use crate::state::short;

/// The word naming the folder a harness's gate left.
pub const FOLDER: &str = "HARNESS_GATE_OUT";

/// The folder whose moves the harness's gate judges, as git names it
/// at the top of a tree.
const JUDGED: &str = "harness";

/// How the line opens that the harness's gate, and no other, writes
/// in its log of what it judged.
pub(super) const JUDGES: &str = "the folder harness, judged";

/// The gate's own text, as the tree keeps it.
const PROGRAM: &str = "harness/scripts/merge-gate.sh";

/// The program a head's writer runs to have the gate run and this
/// asked again, with no cell between, as the tree keeps it.
const WRITERS: &str = "harness/scripts/head-lands/lay.sh";

mod by_rules;
mod by_tests;
pub(in crate::ready) mod join;
pub mod merged;
pub mod met;
mod stacked;

/// What a pass's log says of the base its run judged the head
/// against.
pub struct Based<'a> {
    /// The base's whole name.
    pub name: &'a str,
    /// Whether the log says its run held nothing against the base.
    pub unheld: bool,
}

/// What is asked of main since a head left it: whether main has the
/// `harness` folder it had then, and, where it hasn't, whether a
/// merged run lets the head by all the same.
pub type Since<'a> = (
    &'a dyn Fn() -> Result<(), String>,
    &'a dyn Fn() -> Result<String, merged::Unweighed>,
);

/// How a refusal reads: of what the change moved that asks for a
/// pass and why it has none, with how one is made where the last is
/// set.
pub type Worded<'a> = &'a dyn Fn(&str, &str, bool) -> String;

/// Why a head main moved past is no longer what its gate ran.
#[derive(Debug, PartialEq, Eq)]
pub enum Cut {
    /// Git didn't say, and what it said instead.
    Unread(String),
    /// Main moved the folder since the commit the head left it at.
    Moved(String),
    /// Git makes of the two a folder that isn't the head's own,
    /// though main's is as it was at the commit the head left it at.
    Crossed(String),
}

impl Cut {
    /// What a head asked of itself is told.
    pub fn said(&self) -> String {
        match self {
            Self::Unread(why) => format!(
                "whether origin's main has moved {JUDGED}/ since the head left it wasn't \
                 read: {why}"
            ),
            Self::Moved(left) => format!(
                "origin's main has moved {JUDGED}/ since the head left it at {}, so what \
                 would land is a folder git makes of the two, which no gate ran: make the \
                 head again on origin's main, and run the harness's gate at the head that \
                 makes, or lay a kept run told `MAIN_SHA` origin's main, which gates what \
                 git makes of the two with nothing pushed",
                short(left)
            ),
            Self::Crossed(left) => format!(
                "git makes of origin's main and the head a {JUDGED}/ that isn't the head's \
                 own, though main's is as the head left it at {}: a file crossed the \
                 folder's edge on one side and changed on the other, so what would land is \
                 a folder no gate ran: make the head again on origin's main, and run the \
                 harness's gate at the head that makes",
                short(left)
            ),
        }
    }

    /// What a head is told where it is a join that stands in its
    /// place, which no writer makes again.
    pub fn joined(&self) -> String {
        match self {
            Self::Unread(_) => self.said(),
            Self::Moved(left) => format!(
                "origin's main has moved {JUDGED}/ since main {}, which the join was made \
                 over, so what would land is a folder git makes of the join and origin's \
                 main, which no gate ran: lay the join again by a kept run told \
                 `MAIN_SHA` origin's main",
                short(left)
            ),
            Self::Crossed(left) => format!(
                "git makes of origin's main and the join a {JUDGED}/ that isn't the \
                 join's own, though main's is as it was at main {}: a file crossed the \
                 folder's edge on one side and changed on the other, so what would land \
                 is a folder no gate ran: lay the join again by a kept run told \
                 `MAIN_SHA` origin's main",
                short(left)
            ),
        }
    }
}

/// The entry at the top of a tree that `file` lies in, or is.
fn top(file: &str) -> &str {
    file.split('/').next().unwrap_or(file)
}

/// The first of `files`, a head's change, that the harness's gate
/// judges, or none where it judges none of them.
pub fn asked_of(files: &[String]) -> Option<&String> {
    files.iter().find(|file| top(file) == JUDGED)
}

/// What `commit` is told of the first of `files`, its change, that no
/// gate's pass lets by, or nothing where it moves none such.
pub fn barred(commit: &str, files: &[String]) -> Option<String> {
    files.iter().find_map(|file| {
        let top = top(file);
        let why = if top != JUDGED && top.eq_ignore_ascii_case(JUDGED) {
            "an entry at the top of the tree named as the harness's folder is but for \
             case, which never lands: take it out of the branch"
        } else if top.eq_ignore_ascii_case("node_modules") {
            "a node_modules at the top of the tree, which never lands: take it out of \
             the branch"
        } else if file.eq_ignore_ascii_case(".gitattributes") {
            "the attributes above the harness's folder, which neither the harness's gate \
             nor this repository's judges for what they do to the harness's files at \
             checkout: it lands only by an owner's hand with the harness's keeper's \
             word, as a change of its own"
        } else {
            return None;
        };
        Some(format!(
            "{} moves {}, {why}",
            short(commit),
            super::plainly(file)
        ))
    })
}

/// Whether `left` is a pass of `commit`'s own over a base `stands`
/// lets by, and how that base stands: what is wrong with it where it
/// isn't. A log without the harness's gate's own line is another
/// gate's, and a base that isn't a commit's whole name is asked of
/// nothing.
pub fn passed(
    commit: &str,
    left: &Left,
    stands: &dyn Fn(&Based) -> Result<String, String>,
) -> Result<String, String> {
    let (log, base) = own_run(commit, left)?;
    if !log.lines().any(|line| line.starts_with(JUDGES)) {
        return Err(format!(
            "its log holds no line opening «{JUDGES}», which the harness's gate writes of \
             what it judged, so it is another gate's run"
        ));
    }
    if base.len() != 40 || !base.bytes().all(|letter| letter.is_ascii_hexdigit()) {
        return Err(format!(
            "its log names the base {}, which is no commit's whole name",
            super::plainly(base)
        ));
    }
    stands(&Based {
        name: base,
        unheld: log.lines().any(|line| line == stacked::UNHELD),
    })
}

/// Whether origin's `main` holds the base a gate's run judged the
/// head against, in the repository at `repo`: why the pass doesn't
/// stand where it doesn't. A merged run weighs what lands whatever
/// main the pass met, but a base of no main's line is no run of the
/// gate against this repository's main at all. Whether main has moved
/// a judge is asked from the merged run's own main (`merged.rs`).
fn on_main(repo: &Path, base: &str, main: &str) -> Result<(), String> {
    crate::git_at(repo, &["merge-base", "--is-ancestor", base, main])
        .map(|_| ())
        .map_err(|_| {
            format!(
                "its run judged the head against {}, which origin's main doesn't hold, \
                 so it is no pass over a main of this repository's",
                short(base)
            )
        })
}

/// How the pass over `based`, the commit a gate's run judged the head
/// against, stands for `commit` on `main` in the repository at
/// `repo`: its `harness` folder is the one main has, or it is a
/// stacked head's made early (`stacked`). Why the pass doesn't stand
/// where neither holds, or where git didn't say. A tree with no such
/// folder has the same none as another. Git is asked from the top of
/// the tree: asked from a folder under it, it would read no harness
/// on either side and call the two the same.
fn unmoved(repo: &Path, based: &Based, (main, commit): (&str, &str)) -> Result<String, String> {
    let base = based.name;
    let at = |commit: &str| folder_at(repo, commit);
    let theirs = at(base).map_err(|why| {
        format!(
            "the base its run named, {}, wasn't read here: {why}",
            short(base)
        )
    })?;
    let mains =
        at(main).map_err(|why| format!("origin's main wasn't read for its {JUDGED}/: {why}"))?;
    if theirs == mains {
        return Ok(format!("over a base whose {JUDGED}/ is main's still"));
    }
    let moved = format!(
        "its run judged the head against {}, and origin's main has moved {JUDGED}/ since, \
         so it is a pass over a harness main no longer has",
        short(base)
    );
    stacked::stands(repo, based, main, commit).map_err(|why| match why {
        None => moved.clone(),
        Some(why) => format!(
            "{moved}; nor does it stand as a pass made early over an older main, since {why}"
        ),
    })
}

/// What git lists of the `harness` folder at `commit`, from the top
/// of the tree in the repository at `repo`.
fn folder_at(repo: &Path, commit: &str) -> Result<String, String> {
    crate::said_at(repo, &["ls-tree", "--full-tree", commit, "--", JUDGED])
}

/// Whether `main` still has the `harness` folder it had where
/// `commit` left it, in the repository at `repo`, and git makes of
/// the two the head's own: what the head is told where main has moved
/// the folder since, where what git makes is another, or where git
/// didn't say.
fn uncut(repo: &Path, commit: &str, main: &str) -> Result<(), Cut> {
    let unread = Cut::Unread;
    let left = crate::said_at(repo, &["merge-base", main, commit]).map_err(unread)?;
    let left = left.trim();
    if folder_at(repo, left).map_err(unread)? != folder_at(repo, main).map_err(unread)? {
        return Err(Cut::Moved(left.to_owned()));
    }
    // A file one side takes across the folder's edge and the other
    // changes where it lay is in neither folder's change, and git lands
    // it changed. Two that git can't merge are refused as that, not here.
    let Some(made) = super::which::merge_of(repo, main, commit).map_err(unread)? else {
        return Ok(());
    };
    if folder_at(repo, &made).map_err(unread)? == folder_at(repo, commit).map_err(unread)? {
        return Ok(());
    }
    Err(Cut::Crossed(left.to_owned()))
}

/// What a head with no pass opens on: what it `moved` that asks for
/// one and `why` it has none.
pub fn owed(commit: &str, moved: &str, why: &str) -> String {
    format!(
        "{} moves {}, which merges on the harness's gate passed at the head, and {why}",
        short(commit),
        super::plainly(moved)
    )
}

/// What a head with no pass is told: what it `moved` that asks for
/// one and `why` it has none, then how one is made and read: by the
/// one program its writer runs, said first, since the steps by hand
/// after it were what a writer asked a cell to do in its place.
fn refusal(commit: &str, moved: &str, why: &str) -> String {
    format!(
        "{}; \
         its writer runs main's copy of one program at the pushed head, from a \
         checkout of this repository on a machine with a run road, as a command in \
         the background, `git fetch -q origin main && git show FETCH_HEAD:{WRITERS} | \
         bash -s -- ADDRESS {commit} BRANCH`, ADDRESS its own mesh address and BRANCH \
         the head's on origin: it has the gate run on a run machine and this asked \
         again there, ends 0 on a yes written on the head, and asks no cell \
         (harness/docs/before-the-gate.md). By hand in its place: \
         on a cloud room, in a tree of this repository at the head with the harness's \
         packages installed in its harness folder (`pnpm install --frozen-lockfile` \
         there), run main's copy of the gate from that folder, `cd harness && \
         {FOLDER}=FOLDER bash MAINTREE/{PROGRAM} {commit}`, MAINTREE the whole path of \
         a tree of this repository at origin's main and FOLDER a whole path that is \
         this head's alone, and ask again as `{FOLDER}=FOLDER merge-net ready \
         {commit}` wherever such a folder lies: on that machine, or where the `out` \
         folder of a kept run (`harness/scripts/hgate-run.sh`) was carried back",
        owed(commit, moved, why)
    )
}

/// How a head asked of itself, `commit`, is refused.
fn as_itself(commit: &str) -> impl Fn(&str, &str, bool) -> String + '_ {
    move |moved, why, how| {
        if how {
            refusal(commit, moved, why)
        } else {
            owed(commit, moved, why)
        }
    }
}

/// Whether the harness's gate lets `commit`, whose change is `files`,
/// merge, by what `cut` says of main since the head left it, the
/// folder `named` and what `stands` says of its run's base: what is
/// told of a pass that stands, nothing where none is
/// asked, and the refusal where one is owed or where no pass could
/// let the change by. A head main moved the harness under is let by
/// where a merged run is `weighed` to, and `stands` is then told so
/// with the base. A refusal reads as `worded` has it.
pub fn judged(
    commit: &str,
    files: &[String],
    named: Option<&Path>,
    (cut, weighed): Since,
    stands: &dyn Fn(&Based, bool) -> Result<String, String>,
    worded: Worded,
) -> Result<Option<String>, String> {
    if let Some(never) = barred(commit, files) {
        return Err(never);
    }
    let Some(moved) = asked_of(files) else {
        return Ok(None);
    };
    let over = match cut().map_err(|why| (why, weighed())) {
        Ok(()) => None,
        Err((_, Ok(over))) => Some(over),
        Err((why, Err(unweighed))) => {
            return Err(worded(moved, &format!("{why}{}", unweighed.said()), false));
        }
    };
    let Some(folder) = named else {
        return Err(worded(
            moved,
            &format!("{FOLDER} names no folder here to read that pass from"),
            true,
        ));
    };
    let shown = super::plainly(&folder.display().to_string());
    let left = left_in(folder, commit);
    let based = |base: &Based| stands(base, over.is_some());
    match (passed(commit, &left, &based), &over) {
        (Ok(how), None) => Ok(Some(format!(
            "the harness's gate passed at {}, {how} ({shown}); that main's copy of the \
             gate ran is its writer's word",
            short(commit)
        ))),
        (Ok(_), Some(over)) => Ok(Some(format!(
            "the harness's gate passed at {} ({shown}), and {over}",
            short(commit)
        ))),
        (Err(wrong), _) => Err(worded(
            moved,
            &format!(
                "the folder {FOLDER} names, {shown}, is no pass of it: {wrong}{}",
                super::writers::without(folder, &left)
            ),
            true,
        )),
    }
}

/// The folder the environment `named` names by `word`: none where
/// the word is unset or empty.
fn folder_named(named: &dyn Fn(&str) -> Option<OsString>, word: &str) -> Option<PathBuf> {
    named(word)
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
}

/// The folder the gate's pass lies in, as the environment `named`
/// names it. The pass is read from it ([`here`]), and a yes that
/// stands past a move of main asks it for a join's file
/// (`weighed/apart.rs`): a check and a use, which one reading keeps
/// on one folder.
pub fn gate_named(named: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    folder_named(named, FOLDER)
}

/// What `head`, whose change `moved` what asks for a pass, is told
/// where the folder `gate` holds a join's word and gives no join for
/// `kind`, each by what its head does next (`join.rs`). The reason
/// holds what git said and a path of the repository's, so it is said
/// as the folder's name is, with nothing in it that a terminal acts
/// on (council 000080, M).
fn unjoined(head: &str, moved: &str, gate: &Path, kind: &join::Unjoined) -> String {
    let shown = super::plainly(&gate.display().to_string());
    let why = super::plainly(kind.why());
    let file = join::FILE;
    match kind {
        join::Unjoined::Word(_) => {
            let why = format!(
                "the folder {FOLDER} names, {shown}, is no pass of it: {why}; that file \
                 is read in the place of the head's own pass, so it is taken out of the \
                 folder for a pass at the head itself to be read"
            );
            refusal(head, moved, &why)
        }
        // Council 000077, B: no run mends this, so none is told: the
        // one thing named to take out is what the why names, and the
        // word stays, with nothing said of its own fault (council
        // 000081, P).
        join::Unjoined::Here(_) => owed(
            head,
            moved,
            &format!(
                "the folder {FOLDER} names, {shown}, holds a {file}, and no join is made \
                 in this repository: {why}"
            ),
        ),
        // Councils 000078, D, and 000079, A: what couldn't be read
        // isn't told as no join being made, and the word stays; what
        // kept the read from being made mostly stands until it is
        // mended, so the head is sent to that and not to ask again.
        // Council 000080, H: the word isn't said to be at no fault,
        // which nothing has shown where a git failed on it.
        join::Unjoined::Unread(_) => owed(
            head,
            moved,
            &format!(
                "the folder {FOLDER} names, {shown}, holds a {file}, and whether a join \
                 is made in this repository couldn't be read: {why}; the {file} stays in \
                 the folder, and what the reason names is mended for the read to be made"
            ),
        ),
        // Council 000079, C: which of the word and the repository
        // is at fault isn't known, so no run is told and the word is
        // taken out only where the command named shows nothing set.
        join::Unjoined::Differs(_) => owed(
            head,
            moved,
            &format!(
                "the folder {FOLDER} names, {shown}, is no pass of it as it stands: \
                 {why}; with what is set taken out the {file} is read as it stands, and \
                 where nothing is set the {file} is taken out of the folder for a pass \
                 at the head itself to be read"
            ),
        ),
    }
}

/// [`judged`], of the folders this ask's environment, `named`, names
/// by the pass's word and the merged run's, and what git reads of
/// `main` in the repository at `repo`. An empty word names no folder.
/// Where the pass's folder holds a join's word, the pass is read at
/// the commit of that join in the head's place, over the main the
/// join names, and a refusal is worded for the head (`join.rs`).
pub fn here(
    repo: &Path,
    head: &str,
    main: &str,
    files: &[String],
    named: &dyn Fn(&str) -> Option<OsString>,
) -> Result<Option<String>, String> {
    let gate = gate_named(named);
    let at = |commit: &str, join: Option<&join::Join>| {
        let itself = as_itself(commit);
        judged(
            commit,
            files,
            gate.as_deref(),
            (
                &|| {
                    uncut(repo, commit, main)
                        .map_err(|cut| join.map_or_else(|| cut.said(), |_| cut.joined()))
                },
                &|| {
                    let folder = folder_named(named, merged::FOLDER);
                    merged::lets(repo, commit, main, folder.as_deref())
                },
            ),
            &|based, weighed| {
                if let Some(join) = join {
                    join.over(based.name)?;
                }
                if weighed {
                    on_main(repo, based.name, main).map(|()| String::new())
                } else {
                    unmoved(repo, based, (main, commit))
                }
            },
            &|moved, why, how| match join {
                Some(join) => join.refused(head, moved, why),
                None => itself(moved, why, how),
            },
        )
    };
    let joined = match (barred(head, files), asked_of(files), &gate) {
        (None, Some(moved), Some(gate)) => join::left_in(repo, gate, head, main)
            .map_err(|why| unjoined(head, moved, gate, &why))?,
        _ => None,
    };
    match &joined {
        None => at(head, None),
        Some(join) => {
            at(&join.commit, Some(join)).map(|told| told.map(|told| join.told(head, &told)))
        }
    }
}

#[cfg(test)]
mod tests;
