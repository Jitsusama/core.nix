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

use crate::config::{Config, Package};
use crate::environment::run;
use crate::version::{self, Place};

/// What a followed ref has an update take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Followed {
    /// The commit the ref names: on the branch's own line, and at or
    /// past what is installed.
    Takes(String),
    /// What is installed, since the ref names a commit behind it, or
    /// none yet.
    Stays {
        installed: String,
        names: Option<String>,
    },
}

/// What an update says of the package `name`, left at `installed` by
/// `reference`, which names `names` when it names a commit.
#[must_use]
pub fn stays(name: &str, installed: &str, reference: &str, names: Option<&str>) -> String {
    match names {
        Some(names) => format!(
            "{name}: stays at {installed}, since {reference} names {names}, which is behind it"
        ),
        None => format!("{name}: stays at {installed}, since {reference} names no commit yet"),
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
/// lay. `None` when the mirror has no such ref.
fn named(
    config: &Config,
    place: &Place,
    reference: &str,
    env: &[(String, String)],
) -> Option<String> {
    let mirror = place.mirror();
    let held = run(
        &config.git,
        &["show-ref", "--verify", "--hash", reference],
        &mirror,
        env,
    )
    .ok()?;
    let commit = format!("{held}^{{commit}}");
    run(
        &config.git,
        &["rev-parse", "--verify", "--quiet", &commit],
        &mirror,
        env,
    )
    .ok()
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
/// Says why nothing is taken: the ref names no commit and nothing is
/// installed, or it names one off the branch's own line, or one that
/// what is installed is neither behind nor past.
pub fn followed(
    config: &Config,
    package: &Package,
    reference: &str,
    place: &Place,
    head: &str,
    env: &[(String, String)],
) -> Result<Followed, String> {
    let installed = place.current_commit();
    let Some(commit) = named(config, place, reference, env) else {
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
            "{reference} of {} names {commit}, which {} never stood at on its own line, \
             so nothing was built",
            package.url, package.branch
        ));
    }
    let Some(installed) = installed else {
        return Ok(Followed::Takes(commit));
    };
    if version::reaches(config, place, &installed, &commit, env)? {
        Ok(Followed::Takes(commit))
    } else if version::reaches(config, place, &commit, &installed, env)? {
        Ok(Followed::Stays {
            installed,
            names: Some(commit),
        })
    } else {
        Err(format!(
            "{reference} of {} names {commit}, and {installed}, which is installed, \
             is neither behind it nor past it, so nothing was built",
            package.url
        ))
    }
}
