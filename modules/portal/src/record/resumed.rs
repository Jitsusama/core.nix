//! What the harness says to a session once a summary has taken the
//! talk's place, which the page leaves out. The note of the summary
//! stands over it and says the same («Compacted from N tokens»),
//! and the rest tells the model to carry on: none of it was said to
//! him, and a long talk held a row of it under every such note.
//!
//! Another extension may put words of its own after the harness's
//! on the message's way into the log, and those are said still.
//! What the harness says where a summary failed is said whole, as
//! no note of the page says that.
//!
//! The words are the harness's (its compaction's resume.ts), and
//! nothing holds these to them. A message worded another way is
//! none here, and the page says it whole on one row, as it did
//! every one before.

/// What the harness says after a summary took the talk's place.
const RESUMED: &str = "[Automated message, no human input: the context was compacted to keep \
                       this session affordable.] Carry on with what you were working on, from \
                       where you left off.";

/// What `words` say beyond the harness's line after a summary: all
/// of them where they don't begin by it, and nothing where they are
/// that line alone.
pub(super) fn beyond(words: &str) -> &str {
    words.strip_prefix(RESUMED).unwrap_or(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_after_a_summary_is_left_out_and_what_follows_it_kept() {
        assert_eq!(beyond(RESUMED), "", "the harness's line alone");
        let more = format!("{RESUMED}\n\nA quest is loaded.");
        assert_eq!(beyond(&more), "\n\nA quest is loaded.", "words after it");
        // Where a summary failed no note says so, and the line stays.
        let failed = "[Automated message, no human input: compacting the context failed, so \
                      it was left as it is.] Carry on with what you were working on, from \
                      where you left off.";
        assert_eq!(beyond(failed), failed, "a summary that failed");
        let other = "[Automated message, no human input: carry on]";
        assert_eq!(beyond(other), other, "another of the harness's lines");
        let quoted = format!("He said: {RESUMED}");
        assert_eq!(beyond(&quoted), quoted, "the line quoted in other words");
    }
}
