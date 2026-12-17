//! What a head's runs left to the net at main, said again with its yes.
//!
//! Main names the checks no run before a merge builds, each with the
//! twin a gate builds in its place
//! (`tools/merge-net/left-to-the-net.txt`). changed-checks reads that
//! list at a head's merge base and leaves each such check the change
//! moved, saying so in a line of what it prints
//! (`tools/changed-checks/src/left/net.rs`), which nix-offload keeps
//! with the run's pass. `ready` says each such line again, from the
//! records of the passes it merges a head on, so a yes shows what no
//! gate built. It reads no list itself: what was left is what a run
//! that passed says it left, by main's copy at that run's base, so the
//! list has one reader and a head can't leave its own check out here
//! either.

use crate::state::short;

/// What opens a line of changed-checks' own among what it prints.
const PROGRAM: &str = "changed-checks: ";

/// What opens the line a run says a check left by, after its name.
const SAID: &str = "left to the net at main: ";

/// The lines of `record`, nix-offload's of what passed at a commit, in
/// which a run said it left a check to the net, without the program's
/// name.
fn left_in(record: &str) -> Vec<String> {
    record
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .flat_map(|run| {
            let printed = run["printed"].as_str().unwrap_or_default();
            let left = printed
                .lines()
                .filter_map(|line| line.strip_prefix(PROGRAM))
                .filter(|said| said.starts_with(SAID));
            left.map(str::to_owned).collect::<Vec<_>>()
        })
        .collect()
}

/// What `records`, each a commit and what passed at it, say was left
/// to the net, each line once, with the commit whose run said it
/// first.
fn said<'a>(records: impl Iterator<Item = (&'a str, String)>) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut said = Vec::new();
    for (at, record) in records {
        for line in left_in(&record) {
            if !lines.contains(&line) {
                said.push(format!(
                    "{line}, as the run that passed at {} said",
                    short(at)
                ));
                lines.push(line);
            }
        }
    }
    said
}

/// Hand `tell` what the runs a head merges on left to the net: those
/// that passed at `commit`, then at each of `passes`, the commits
/// whose passes speak for it.
pub fn tell(commit: &str, passes: &[&str], tell: &dyn Fn(&str)) {
    let at = [commit].into_iter().chain(passes.iter().copied());
    for left in said(at.map(|at| (at, super::super::record(at)))) {
        tell(&left);
    }
}

#[cfg(test)]
mod tests {
    use super::said;

    /// A record's line of a run that printed `printed`.
    fn run(printed: &str) -> String {
        format!(
            "{}\n",
            serde_json::json!({"dir": null, "printed": printed, "run": []})
        )
    }

    const LEFT: &str = "changed-checks: left to the net at main: shipped; its twin in-dev is \
                        built here, where the change moved it";

    #[test]
    fn a_line_a_run_said_of_a_check_left_is_said_again_with_its_commit() {
        let printed = format!("{LEFT}\nKIND   CHECK\nleft   shipped\nchanged  in-dev\n");
        let records = [("0123456789abcdef", run(&printed))];
        assert_eq!(
            said(records.into_iter()),
            [
                "left to the net at main: shipped; its twin in-dev is built here, where the \
              change moved it, as the run that passed at 0123456789ab said"
            ]
        );
    }

    #[test]
    fn a_check_two_runs_left_is_said_once_by_the_first() {
        let records = [
            ("aaaaaaaaaaaaaaaa", format!("{}{}", run(LEFT), run(LEFT))),
            ("bbbbbbbbbbbbbbbb", run(LEFT)),
        ];
        let said = said(records.into_iter());
        assert_eq!(said.len(), 1, "the same line was said twice: {said:?}");
        assert!(
            said[0].ends_with("as the run that passed at aaaaaaaaaaaa said"),
            "the line names another run than the first: {said:?}"
        );
    }

    #[test]
    fn a_run_that_left_nothing_or_a_line_that_is_no_record_says_nothing() {
        let records = [
            ("aaaaaaaaaaaaaaaa", run("KIND  CHECK\nleft  to\n")),
            (
                "bbbbbbbbbbbbbbbb",
                "left to the net at main: a\n".to_owned(),
            ),
            ("cccccccccccccccc", String::new()),
        ];
        assert_eq!(said(records.into_iter()), [] as [String; 0]);
    }
}
