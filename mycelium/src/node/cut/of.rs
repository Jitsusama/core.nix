//! What a start's tree is cut of, as the word in its `zone` asks, and
//! the program a machine declares for each: a zone of a many-zoned
//! repository, by its `cut`, or a repository the machine has a
//! checkout of, by its `repository`.
//!
//! The word is judged here whatever node asked the start, so a
//! program run as the sessions' account is handed only a zone of
//! plain parts or a repository as a node spells one itself: no
//! asker's letters name an option, a path or a program to it.
//!
//! And which of the words a start goes within names such a program,
//! or the one that makes a sprout's own folder, as its holder is
//! told it ([`told`]): a holder reads its launcher anew as
//! each start begins, and a launcher takes those words for a
//! session's start only where they name the program it declares
//! itself, so the holder reads that program with the launcher.

use std::path::{Path, PathBuf};

use crate::declared::{Declared, TreeProgram, Trees};
use crate::hold::launcher::{Follows, TreeWord};
use crate::wire::CutTree;

/// What a tree is cut of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::node) enum CutOf {
    /// A zone of a many-zoned repository, a path within its checkout,
    /// checked out in the tree.
    Zone(PathBuf),
    /// A repository the machine has a checkout of, as a start carries
    /// one ([`crate::sprout::carried`]).
    Repository(String),
}

impl CutOf {
    /// The tree called `name` that is cut of it, as a start's answer
    /// and the lines of its hold say one.
    pub(in crate::node) fn named(self, name: String) -> CutTree {
        match self {
            Self::Zone(zone) => CutTree::of_zone(name, zone),
            Self::Repository(spelled) => CutTree::of_repository(name, spelled),
        }
    }
}

/// What `asked`, the word in a start's `zone`, asks a tree be cut of:
/// a zone a cut may be given ([`super::is_a_zone`]), or a repository
/// as a start carries one ([`crate::sprout::is_carried`]), which holds
/// a colon and so is never a zone; none where it is neither.
pub(in crate::node) fn of(asked: &Path) -> Option<CutOf> {
    if super::is_a_zone(asked) {
        return Some(CutOf::Zone(asked.to_owned()));
    }
    let spelled = asked.to_str()?;
    crate::sprout::is_carried(asked).then(|| CutOf::Repository(spelled.to_owned()))
}

/// The program `trees` declares to cut a tree of `of`: its `cut` for
/// a zone, its `repository` for a repository, and none where the
/// machine declares none for that.
pub(in crate::node) fn program<'a>(trees: &'a Trees, of: &CutOf) -> Option<&'a Path> {
    match of {
        CutOf::Zone(_) => Some(trees.cut.as_path()),
        CutOf::Repository(_) => trees.repository.as_deref(),
    }
}

/// How many words stand before the program in the words a start
/// goes within after its launcher's, those that cut its tree
/// ([`super::cut_by`]) and those that make its own folder
/// ([`super::within_own`]) alike: `sh -c WORDS cut` or `sh -c WORDS
/// own`.
const BEFORE_THE_PROGRAM: usize = 4;

/// The word, of those a start goes `within`, that names the program
/// `trees` declares for its tree, and the key it is declared under,
/// as its holder is told them: of a start whose first `launcher`
/// words are its launcher's, that cuts the `tree` answered beside
/// those words or has its `own` folder made by them
/// ([`super::within_as_declared`]). None where it does neither, and
/// none where the word at that place isn't the program declared, so a
/// holder is never told to read a program into another word's place.
fn program_word(
    trees: Option<&Trees>,
    (within, launcher): (&[String], usize),
    (tree, own): (Option<&CutTree>, bool),
) -> Option<TreeWord> {
    let key = match tree {
        Some(tree) if tree.repository.is_some() => TreeProgram::Repository,
        Some(_) => TreeProgram::Cut,
        None if own => TreeProgram::Own,
        None => return None,
    };
    let word = launcher + BEFORE_THE_PROGRAM;
    let declared = trees?.program(key)?;
    let named = within.get(word).map(Path::new);
    (named == Some(declared)).then_some(TreeWord { word, key })
}

/// What the holder of a start is told of its launcher, `follows`,
/// saying too which word of those it goes `within` names its tree's
/// program, by what the machine has `declared` and whether the start
/// cuts a tree or has its own folder `made` ([`program_word`]).
pub(in crate::node) fn told(
    follows: Follows,
    declared: Option<&Declared>,
    within: &[String],
    made: (Option<&CutTree>, bool),
) -> Follows {
    let trees = declared.and_then(|said| said.trees.as_ref());
    let word = program_word(trees, (within, follows.words), made);
    follows.naming(word)
}

/// Whether `trees`, as a machine declares them or doesn't, cut a tree
/// of the repository a start carries as `spelled`.
pub(in crate::node) fn cuts_repository(trees: Option<&Trees>, spelled: &Path) -> bool {
    let of = of(spelled).filter(|of| matches!(of, CutOf::Repository(_)));
    trees
        .zip(of)
        .is_some_and(|(trees, of)| program(trees, &of).is_some())
}
