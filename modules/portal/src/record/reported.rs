//! How a piece of background work ended, as the page says it: a row
//! of which job it was, the start of its command and how it ended.
//!
//! The harness hands a session each job's end under a line that
//! says no person typed it, then the job's number and what it was,
//! then, for a command, its start again with how it ended and the
//! last of what it printed. Said whole on one row at his width, that
//! was the harness's line and the command's start twice, and the
//! row ended before it said how the job had.
//!
//! The words are the harness's (its job-workflow), and nothing
//! holds these to them. A report worded another way is none here,
//! and the page says it whole on one row, as it did every one
//! before.
//!
//! That a job failed is the harness's word on how its command
//! itself ended, and not on the work in it: a script that ends 0
//! over a build it says failed is a row heard like any other, the
//! row having nothing else to go by.

use super::Kind;

/// What the harness says over a job's report, up to the job's
/// number.
const OVER: &str = "[Automated message, no human input: background work is reporting.]\n\n[";

/// What ends a job's number, before what the job was.
const WAS: &str = "] ";

/// What the harness begins the end of a job that failed by.
const FAILED: &str = "Failed. ";

/// The row of a job's report in `words`: its number and how it
/// ended, what it was said once, its line ends left for whoever cuts
/// the row. It is of the kind a call that failed is where the
/// harness says the job did, so a run of jobs that passed doesn't
/// bury the one that didn't, and else a thing heard. None where the
/// words are no such report.
pub(super) fn reported(words: &str) -> Option<(Kind, String)> {
    let (job, report) = words.strip_prefix(OVER)?.split_once(WAS)?;
    let (was, ended) = report.split_once('\n')?;
    let number = job.strip_prefix('j')?;
    let numbered = !number.is_empty() && number.bytes().all(|digit| digit.is_ascii_digit());
    // A command's end names the command again, where another job's
    // words (a strip gone stale, a reply that only waits) don't.
    let again = ended.contains(&format!("`{was}`"));
    let said = if again {
        String::new()
    } else {
        format!("{was}: ")
    };
    let kind = if ended.starts_with(FAILED) {
        Kind::Failed
    } else {
        Kind::Heard
    };
    numbered.then(|| (kind, format!("{job} {said}{ended}")))
}

#[cfg(test)]
mod tests {
    use super::{Kind, reported};

    /// What the harness says over every job's report.
    const OVER: &str = "[Automated message, no human input: background work is reporting.]";

    #[test]
    fn a_command_s_end_is_a_row_of_its_job_its_start_once_and_how_it_ended() {
        let words = format!(
            "{OVER}\n\n[j5] cd ~/trees/worktr...\n`cd ~/trees/worktr...` exited 0 after 1 \
             minute 30s.\ntest result: ok. 7 passed"
        );
        let row = "j5 `cd ~/trees/worktr...` exited 0 after 1 minute 30s.\n\
                   test result: ok. 7 passed";
        assert_eq!(
            reported(&words),
            Some((Kind::Heard, row.to_owned())),
            "neither the harness's line nor its command's start a second time"
        );
        let words = format!(
            "{OVER}\n\n[j6] cargo test\nFailed. `cargo test` exited 101 after 10 seconds.\n(no \
             output)"
        );
        let row = "j6 Failed. `cargo test` exited 101 after 10 seconds.\n(no output)";
        assert_eq!(
            reported(&words),
            Some((Kind::Failed, row.to_owned())),
            "that it failed is said as the harness says it, and is its kind"
        );
        // Only the harness's own word at its end's start says so.
        let words = format!("{OVER}\n\n[j7] grep Failed. log\n`grep Failed. log` exited 0.");
        let row = "j7 `grep Failed. log` exited 0.";
        assert_eq!(
            reported(&words),
            Some((Kind::Heard, row.to_owned())),
            "a command that names the word and passed"
        );
    }

    #[test]
    fn a_job_that_was_no_command_is_a_row_of_what_it_was_and_what_it_says() {
        let words = format!(
            "{OVER}\n\n[j31] set the strip to where the work stands\nThe run before this did \
             17 turns."
        );
        let row = "j31 set the strip to where the work stands: The run before this did 17 \
                   turns.";
        assert_eq!(
            reported(&words),
            Some((Kind::Heard, row.to_owned())),
            "what it was is said once, before what it says"
        );
    }

    #[test]
    fn words_that_are_no_job_s_report_are_reported_as_nothing() {
        let carried = "[Automated message, no human input: carry on]\n\n[j1] ls\n`ls` exited 0.";
        assert_eq!(reported(carried), None, "another line of the harness's");
        let named = format!("{OVER}\n\n[fleet] three ran\n`three ran` ended.");
        assert_eq!(reported(&named), None, "what isn't numbered as a job is");
        let bare = format!("{OVER}\n\n[j] ls\n`ls` exited 0.");
        assert_eq!(reported(&bare), None, "a job of no number");
        let short = format!("{OVER}\n\n[j7] ls");
        assert_eq!(reported(&short), None, "a report that says no end");
    }
}
