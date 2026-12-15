//! What a build's log says of its derivations: those Nix began to
//! build, and those it says it couldn't, with why.
//!
//! nix 2.35.6 says of each derivation it couldn't build a line
//! `error: Cannot build '<file>'.` and, on the next, set in from the
//! margin, `Reason: builder failed with exit code N.` of one whose own
//! builder ended red, or `Reason: N dependency failed.` of one that
//! only waited on such a one. Where more than one word it was handed
//! failed, a last line names them all and ends ` failed`. The words
//! are read to the letter: any other line that begins `error:`, a
//! builder's hook's among them, which opens as that last line does and
//! goes on to say why, a reason this doesn't know, or a file not
//! written as a store's path is kept as the build having failed some
//! other way, and nothing is then built once more for what ended red
//! (`beneath`).

use std::collections::BTreeSet;

use super::super::written_as_a_path;

/// What Nix said of its derivations, read a line at a time as the log
/// is passed on.
#[derive(Debug, Default, PartialEq)]
pub struct Said {
    /// The derivations Nix said it was building, here or on a builder.
    pub built: BTreeSet<String>,
    /// Those whose own builder ended red.
    red: BTreeSet<String>,
    /// The first line saying the build failed some other way, or in
    /// words this doesn't know.
    beside: Option<String>,
    /// The derivation the last line said couldn't be built, why being
    /// due on the next.
    unbuilt: Option<String>,
}

/// The file a line names between `before` and the next `'`, where it
/// is written as a derivation's path in a store.
fn file<'a>(line: &'a str, before: &str) -> Option<&'a str> {
    let (file, _) = line.strip_prefix(before)?.split_once('\'')?;
    written_as_a_path(file).then_some(file)
}

/// Whether `why` says a derivation only waited on others that failed.
fn waited(why: &str) -> bool {
    why.split_once(' ').is_some_and(|(count, rest)| {
        count.parse::<u32>().is_ok()
            && ["dependency failed.", "dependencies failed."].contains(&rest)
    })
}

/// Whether `line` is the one Nix ends on, naming each word that
/// failed between quotes and nothing after.
fn closing(line: &str) -> bool {
    let all = line.strip_prefix("error: build of ");
    all.and_then(|all| all.strip_suffix(" failed"))
        .is_some_and(|all| {
            all.split(", ").all(|one| {
                one.len() > 2 && one.starts_with('\'') && one.ends_with('\'') && !one.contains(' ')
            })
        })
}

impl Said {
    /// Take `line`, the next the build said.
    pub fn read(&mut self, line: &str) {
        if let Some(unbuilt) = self.unbuilt.take() {
            match line.trim_start().strip_prefix("Reason: ") {
                Some(why) if why.starts_with("builder failed with exit code ") => {
                    self.red.insert(unbuilt);
                }
                Some(why) if waited(why) => {}
                _ => self.other(line),
            }
        } else if let Some(built) = file(line, "building '") {
            self.built.insert(built.to_owned());
        } else if let Some(unbuilt) = file(line, "error: Cannot build '") {
            self.unbuilt = Some(unbuilt.to_owned());
        } else if line.starts_with("error:") && !closing(line) {
            self.other(line);
        }
    }

    /// Keep `line` as the first that says the build failed otherwise.
    fn other(&mut self, line: &str) {
        self.beside.get_or_insert_with(|| line.to_owned());
    }

    /// The derivations whose own builders ended red, where that is all
    /// the build said failed; none where nothing did, or where it
    /// failed some other way too, a reason never given among them.
    pub fn red(&self) -> Option<Vec<&str>> {
        let only = self.beside.is_none() && self.unbuilt.is_none() && !self.red.is_empty();
        only.then(|| self.red.iter().map(String::as_str).collect())
    }

    /// What else the build said failed, where builders ended red and
    /// that wasn't all: its first such line, or the derivation it gave
    /// no reason for.
    pub fn unread(&self) -> Option<String> {
        if self.red.is_empty() {
            return None;
        }
        let unbuilt = || Some(format!("no reason given for {}", self.unbuilt.as_ref()?));
        self.beside.clone().or_else(unbuilt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is said of `lines`, read in turn.
    fn said(lines: &[&str]) -> Said {
        let mut said = Said::default();
        for line in lines {
            said.read(line);
        }
        said
    }

    const RED: &str = "error: Cannot build '/nix/store/abc-dep.drv'.";
    const WAITED: &str = "error: Cannot build '/nix/store/abc-check.drv'.";

    #[test]
    fn a_builder_that_failed_is_red_and_what_waited_on_it_is_not() {
        let said = said(&[
            RED,
            "       Reason: builder failed with exit code 1.",
            "       Output paths:",
            "         /nix/store/abc-dep",
            WAITED,
            "       Reason: 1 dependency failed.",
            "error: build of '/nix/store/abc-check.drv^*', '/nix/store/abc-b.drv^*' failed",
        ]);
        assert_eq!(said.red(), Some(vec!["/nix/store/abc-dep.drv"]));
    }

    #[test]
    fn a_reason_this_doesnt_know_or_never_given_leaves_nothing_red() {
        for reason in [
            "       Reason: timed out after 3600 seconds of silence.",
            "       Reason: builder failed due to signal 9 (Killed).",
            "dep> a line of its log",
        ] {
            assert_eq!(said(&[RED, reason]).red(), None, "{reason}");
        }
        assert_eq!(said(&[RED]).red(), None, "a reason never given");
    }

    #[test]
    fn any_other_error_beside_a_red_leaves_nothing_red() {
        for error in [
            "error: writing to file: No space left on device",
            "error: failed to obtain derivation of '/nix/store/abc-x.drv'",
            "error: Cannot build '/nix/store/abc/../x.drv'.",
        ] {
            let said = said(&[RED, "  Reason: builder failed with exit code 2.", error]);
            assert_eq!(said.red(), None, "{error}");
        }
    }

    // The line that names every word that failed ends ` failed`. A
    // builder's hook opens a line of its own in the same words and goes
    // on to say why, which is a reason this doesn't read.
    #[test]
    fn a_line_that_only_opens_as_the_closing_one_leaves_nothing_red() {
        let reason = "  Reason: builder failed with exit code 1.";
        let closing = "error: build of '/nix/store/abc-check.drv^*' failed";
        assert!(
            said(&[RED, reason, closing]).red().is_some(),
            "Nix's own closing line, whole, should leave the red read"
        );
        for error in [
            "error: build of '/nix/store/abc-dep.drv' on 'ssh-ng://builder' failed: timed out",
            "error: build of '/nix/store/abc-dep.drv^*' failed: no space left",
            "error: build of something else failed",
        ] {
            assert_eq!(said(&[RED, reason, error]).red(), None, "{error}");
        }
    }

    #[test]
    fn what_nix_began_to_build_is_kept_and_a_builders_own_line_is_not() {
        let said = said(&[
            "building '/nix/store/abc-x.drv'...",
            "building '/nix/store/abc-y.drv' on 'ssh-ng://builder'...",
            "x> building '/nix/store/abc-z.drv'...",
            "building '/nix/store/abc-x.drv'...",
            "building 'somewhere else'",
        ]);
        let built: Vec<&str> = said.built.iter().map(String::as_str).collect();
        assert_eq!(built, ["/nix/store/abc-x.drv", "/nix/store/abc-y.drv"]);
        assert_eq!(said.red(), None);
    }
}
