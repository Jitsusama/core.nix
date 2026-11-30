//! Which of a tree's checks are the repository's rules, so a run builds
//! them before the rest (`building.rs`).
//!
//! Every rule's check reads the whole tree, so every change moves them,
//! and they were built with the rest: on 30 November a gate ran its whole
//! course only to fail every-long-file-says-why, which its check says in
//! about a minute, and the gate after the fix paid it all again. Built
//! first, a broken rule ends the build before the rest begins, in the
//! rule's own check's words, as any failed check is told.
//!
//! The rules are built as checks, in Nix's sandbox, rather than by running
//! the tree's own rules script: a run kept to the lent builders runs a
//! changed-checks of its own rather than the commit's, since a fenced
//! session writes the commit, and a script from the tree would run
//! outside the sandbox in the builder's account all the same.
//!
//! The rules are the names `tests/rules/checks.nix` gives at its top level,
//! read from the file's text rather than evaluated, so nothing of the tree
//! runs to find them. A rule read wrongly, or not at all, only builds with
//! the rest, as before.

use std::collections::BTreeSet;
use std::path::Path;

/// Where a tree holds its rules' checks.
const RULES: &str = "tests/rules/checks.nix";

/// The rules the tree at `root` holds, by their checks' names.
pub fn named(root: &str) -> BTreeSet<String> {
    let path = Path::new(root).join(RULES);
    match std::fs::read_to_string(&path) {
        Ok(text) => names_in(&text),
        Err(error) => {
            eprintln!(
                "changed-checks: {} couldn't be read, so no rule is built first: {error}",
                path.display()
            );
            BTreeSet::new()
        }
    }
}

/// The names a rules file's text gives at its top level: each line of two
/// spaces' indent that names an attribute, as nixfmt lays out every rule.
fn names_in(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| line.strip_prefix("  "))
        .filter_map(|line| line.split_once(" ="))
        .map(|(name, _)| name)
        .filter(|name| {
            name.starts_with(|first: char| first.is_ascii_lowercase())
                && name
                    .chars()
                    .all(|each| each.is_ascii_lowercase() || each.is_ascii_digit() || each == '-')
        })
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;

    #[test]
    fn the_rules_are_the_names_their_file_gives_at_its_top_level() {
        let text = "{\n  self,\n  onLinux,\n  ...\n}:\n{\n  \
                    every-long-file-says-why = self.lib.everyLongFileSaysWhy pkgs {\n    \
                    src = ../..;\n    waiting = import ./waiting.nix;\n  };\n\n  \
                    every-script-meets-shellcheck-at-its-strictest =\n    x;\n}\n\
                    // onLinux {\n  daemons-agree = self.lib.daemonsAgree pkgs { };\n}\n";
        let named: Vec<_> = names_in(text).into_iter().collect();
        assert_eq!(
            named,
            [
                "daemons-agree",
                "every-long-file-says-why",
                "every-script-meets-shellcheck-at-its-strictest"
            ],
            "a rule was missed, or an argument or a check's own setting was taken for one"
        );
    }

    #[test]
    fn a_tree_without_a_rules_file_has_no_rules_to_build_first() {
        let bare = Scratch::new("rules-bare");
        std::fs::create_dir_all(&*bare).expect("a tree is made");
        assert!(
            named(&bare.to_string_lossy()).is_empty(),
            "a tree without tests/rules/checks.nix named a rule"
        );
        let held = Scratch::new("rules-held");
        std::fs::create_dir_all(held.join("tests/rules")).expect("the rules folder is made");
        std::fs::write(held.join(RULES), "{ ... }:\n{\n  a-rule = x;\n}\n")
            .expect("the rules file is written");
        let named: Vec<_> = named(&held.to_string_lossy()).into_iter().collect();
        assert_eq!(named, ["a-rule"], "the tree's own rules file wasn't read");
    }
}
