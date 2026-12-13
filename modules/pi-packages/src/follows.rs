//! A package that follows a ref: what an update takes in place of its
//! branch's head.
//!
//! A branch's head is whatever landed last, judged or not. A repository
//! whose gate says which of its landings it judged whole says so by a
//! ref of its own, moved forward as each is judged, and a package told
//! that ref takes by itself the commit it names and no other. The ref
//! comes with every fetch, since the mirror takes every ref of its
//! repository (version.rs).
//!
//! Whoever may push to the repository may move the ref, so it says no
//! more than they do, and what it names is held to the branch here: a
//! commit the branch's own line never stood at is refused, as one a
//! merge brought in is, and so is a step back from what is installed,
//! which stays until the ref names a commit at or past it. That keeps
//! out a commit from elsewhere; a landing of the branch's own that
//! nothing judged is kept out by the ref alone. A ref that names
//! nothing yet moves nothing either, and installs nothing where no
//! version is: the branch's head is never taken in its stead.
//!
//! One state has no step back to guard. What is installed that the
//! branch doesn't hold, as after the package turned to another
//! repository or its branch was made again without it, is held by
//! nothing the ref can come to name: the ref's commit is taken, as a
//! package that follows no ref takes such a branch's head, and the
//! update says it crossed ([`Followed::Crosses`]). That is so though
//! what is installed holds the commit, as on a branch wound back: a
//! mirror keeps what its branch dropped only until git prunes it, so
//! staying there would end on a day nothing the repository did
//! decides. Nothing there says the commit taken is the newer, so
//! whoever may make the branch again and move the ref can put an older
//! tree on a follower so; the saying, kept beside the package's
//! versions (crossing.rs), is the trail it leaves.

use crate::config::{Config, Package};
use crate::environment::run;
use crate::version::{self, Place};

/// What a followed ref has an update take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Followed {
    /// The commit the ref names: on the branch's own line, and at or
    /// past what is installed.
    Takes(String),
    /// The commit the ref names, on the branch's own line, where the
    /// branch doesn't hold what is installed: nothing the ref can come
    /// to name is past it.
    Crosses(String),
    /// What is installed, since the ref names a commit that isn't past
    /// it, or none yet.
    Stays {
        installed: String,
        names: Option<Names>,
    },
}

/// The commit a ref names that leaves a package where it is, by where
/// it sits against what is installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Names {
    /// One what is installed holds, on a branch that holds what is
    /// installed: the ref has yet to reach it.
    Behind(String),
    /// One that neither holds what is installed nor is held by it,
    /// where the branch holds what is installed: a commit named by hand
    /// that a merge brought in sits so until the ref passes the merge.
    Apart(String),
}

impl Names {
    /// The commit named.
    #[must_use]
    pub fn commit(&self) -> &str {
        match self {
            Self::Behind(commit) | Self::Apart(commit) => commit,
        }
    }

    /// The same, its commit cut to its first `marks` characters, as a
    /// line shows one.
    #[must_use]
    pub fn cut(&self, marks: usize) -> Self {
        let cut = self
            .commit()
            .get(..marks)
            .unwrap_or(self.commit())
            .to_owned();
        match self {
            Self::Behind(_) => Self::Behind(cut),
            Self::Apart(_) => Self::Apart(cut),
        }
    }
}

/// What an update says of the package `name`, left at `installed` by
/// `reference`, which names `names` when it names a commit.
#[must_use]
pub fn stays(name: &str, installed: &str, reference: &str, names: Option<&Names>) -> String {
    match names {
        Some(Names::Behind(names)) => format!(
            "{name}: stays at {installed}, since {reference} names {names}, which is behind it"
        ),
        Some(Names::Apart(names)) => format!(
            "{name}: stays at {installed}, since {reference} names {names}, \
             which doesn't hold it yet"
        ),
        None => format!("{name}: stays at {installed}, since {reference} names no commit yet"),
    }
}

/// What an update says, once, of the package `name` moved from `from`
/// to a commit of `branch`, which doesn't hold `from`.
#[must_use]
pub fn crossed(name: &str, branch: &str, from: &str) -> String {
    format!(
        "{name}: {branch} doesn't hold {from}, which was installed, so nothing says \
         what it moved to is the newer"
    )
}

/// Whether a version that stays at `commit` can be made again as the
/// settings now say the package is laid: only a commit `head` holds,
/// which one of a repository the package left isn't, and for a folder
/// only one that holds the folder as a folder. Where git can't say, it
/// can't.
#[must_use]
pub fn relays(
    config: &Config,
    package: &Package,
    place: &Place,
    commit: &str,
    head: &str,
    env: &[(String, String)],
) -> bool {
    let mirror = place.mirror();
    version::reaches(config, place, commit, head, env).unwrap_or(false)
        && package.folder.as_ref().is_none_or(|folder| {
            let under = format!("{commit}:{folder}");
            run(&config.git, &["cat-file", "-t", &under], &mirror, env)
                .is_ok_and(|kind| kind == "tree")
        })
}

/// What status says of the ref a package follows: the commit `names`
/// says it names, or that it names none, or why it couldn't be read.
#[must_use]
pub fn told(reference: &str, names: &Result<Option<String>, String>) -> String {
    match names {
        Ok(Some(commit)) => format!("it follows {reference}, which names {commit}"),
        Ok(None) => format!("it follows {reference}, which names no commit yet"),
        Err(why) => format!("it follows {reference}, which couldn't be read: {why}"),
    }
}

/// What an update says of the package `name`, which is at `at` and at
/// what `reference` names: the commit itself, or for a package that is
/// `folder` of its repository the last on that commit's line to move
/// the folder, which is seldom the commit named.
#[must_use]
pub fn stands(name: &str, at: &str, reference: &str, folder: Option<&str>) -> String {
    match folder {
        Some(folder) => {
            format!("{name}: at {at}, the last to move {folder} under what {reference} names")
        }
        None => format!("{name}: at {at}, which {reference} names"),
    }
}

/// The commit `reference` names in the mirror, read by its whole name
/// and no other way: where no ref is so named git would read a branch
/// whose name ends as it does, which anyone who may make a branch could
/// lay. `None` when the mirror has no such ref, or isn't made yet. The
/// refs are listed and the one so named picked out, so git failing is
/// told from a ref that isn't there, which reads as «names no commit
/// yet» and would hide a mirror that can't be read.
///
/// # Errors
///
/// Says why the ref couldn't be read, or that what it names is no
/// commit nor a tag of one.
pub fn named(
    config: &Config,
    place: &Place,
    reference: &str,
    env: &[(String, String)],
) -> Result<Option<String>, String> {
    let mirror = place.mirror();
    if !mirror.exists() {
        return Ok(None);
    }
    let listed = run(
        &config.git,
        &[
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            reference,
        ],
        &mirror,
        env,
    )?;
    let Some(held) = listed
        .lines()
        .filter_map(|line| line.split_once(' '))
        .find_map(|(name, held)| (name == reference).then_some(held))
    else {
        return Ok(None);
    };
    let commit = format!("{held}^{{commit}}");
    run(
        &config.git,
        &["rev-parse", "--verify", "--quiet", &commit],
        &mirror,
        env,
    )
    .map(Some)
    .map_err(|_| format!("{reference} names {held}, which is no commit"))
}

/// Whether `head`'s own line stood at `commit`: read along first
/// parents, so a commit a merge brought in, which the branch holds and
/// never was, is not on it.
fn on_line(
    config: &Config,
    place: &Place,
    commit: &str,
    head: &str,
    env: &[(String, String)],
) -> Result<bool, String> {
    let line = run(
        &config.git,
        &["rev-list", "--first-parent", head],
        &place.mirror(),
        env,
    )?;
    Ok(line.lines().any(|stood| stood == commit))
}

/// What an update of `package` takes, which follows `reference`, its
/// branch being at `head`.
///
/// # Errors
///
/// Says why nothing is taken: the ref couldn't be read or names what
/// is no commit, or it names no commit and nothing is installed, or it
/// names one off the branch's own line.
pub fn followed(
    config: &Config,
    package: &Package,
    reference: &str,
    place: &Place,
    head: &str,
    env: &[(String, String)],
) -> Result<Followed, String> {
    let installed = place.current_commit();
    let read = named(config, place, reference, env)
        .map_err(|why| format!("{why}, so nothing was built of {}", package.url))?;
    let Some(commit) = read else {
        return installed
            .map(|installed| Followed::Stays {
                installed,
                names: None,
            })
            .ok_or_else(|| {
                format!(
                    "{reference} of {} names no commit yet, and nothing is installed, \
                     so nothing was built",
                    package.url
                )
            });
    };
    if !on_line(config, place, &commit, head, env)? {
        return Err(format!(
            "{reference} of {} names {commit}, which isn't on {}'s own line as it stands, \
             the one its first parents make, so nothing was built",
            package.url, package.branch
        ));
    }
    let Some(installed) = installed else {
        return Ok(Followed::Takes(commit));
    };
    if version::reaches(config, place, &installed, &commit, env)? {
        return Ok(Followed::Takes(commit));
    }
    if !version::reaches(config, place, &installed, head, env)? {
        // The branch doesn't hold what is installed, so the ref never
        // comes to hold it: weighed before the two below, which a
        // mirror that pruned what is installed can no longer tell.
        return Ok(Followed::Crosses(commit));
    }
    let names = if version::reaches(config, place, &commit, &installed, env)? {
        Names::Behind(commit)
    } else {
        Names::Apart(commit)
    };
    Ok(Followed::Stays {
        installed,
        names: Some(names),
    })
}
