//! A page made of what a talk's read says: its newest stretch,
//! the stretches before it as each is asked for, and what it
//! gains. A page was made of every line of a log, the oldest
//! first, and walked the branch its newest entry ends itself, by
//! a reader of the page's own for a log here and another for a
//! node's. A talk is read from its newest by one loop for either
//! (`talk::Talk`), the one the window's own buffer of a session
//! reads through, and it says only the branch shown, in
//! stretches: a page of it is those stretches' lines, one after
//! another.
//!
//! What is before the oldest stretch said is the page's first
//! line: that it is still being read, or that it is in a log
//! nobody can give. A node may go on giving none of the talk
//! before, which whoever asked for it says (`stalled`): the line
//! then says that it couldn't be read, until a stretch comes.

use super::talk::{Before, Entry, Said, Stretch, Writing};
use super::{COMING, Kind, Line, MISSING, Page, UNREAD, held};

impl Page {
    /// Takes one thing a talk's read said, and says whether the
    /// page's lines changed.
    ///
    /// A newest stretch takes the place of every line: it is said
    /// first, and again where he went back in the talk or its log
    /// was written anew, which changes nothing where it holds what
    /// the page did. That the talk can't be read, or is again,
    /// changes no line: the page holds what was read, and what
    /// shows it says the rest. Nor does whether a node follows it.
    /// What its session writes now is held as lines before its
    /// entry comes, and that entry takes them (`ahead`).
    pub fn says(&mut self, said: Said) -> bool {
        match said {
            Said::Newest(stretch) => {
                let was = std::mem::take(&mut self.lines);
                self.ahead = 0;
                self.begins(&stretch);
                self.lines != was
            }
            Said::Earlier(stretch) => self.begins(&stretch),
            Said::Gained(entries) => self.gains(&entries),
            Said::Writing(Writing::SoFar(text)) => self.writes(&text),
            // A page draws one line of a call, and asks for no
            // entry whole.
            Said::Lacked(_)
            | Said::Stopped(_)
            | Said::Resumed
            | Said::Followed(_)
            | Said::Writing(Writing::Gone)
            | Said::Whole(_)
            | Said::Withheld { .. } => false,
        }
    }

    /// Says of the talk before the page's first entry, while it is
    /// owed, that it couldn't be read where `stalled`, or that it
    /// is being read still, and says whether the first line
    /// changed. A page that owes none says neither.
    pub fn stalled(&mut self, stalled: bool) -> bool {
        let (was, now) = if stalled {
            (COMING, UNREAD)
        } else {
            (UNREAD, COMING)
        };
        let owed = |line: &&mut Line| line.kind == Kind::Missing && line.text == was;
        let Some(first) = self.lines.first_mut().filter(owed) else {
            return false;
        };
        now.clone_into(&mut first.text);
        true
    }

    /// Puts `stretch` before the lines held, under what is said of
    /// the talk before it, and says whether the page's lines
    /// changed.
    fn begins(&mut self, stretch: &Stretch) -> bool {
        let first = match stretch.before {
            Before::Nothing => None,
            Before::More => Some(COMING),
            Before::Missing => Some(MISSING),
        };
        let first = first.map(|said| Line {
            kind: Kind::Missing,
            at: String::new(),
            text: said.to_owned(),
        });
        let was = std::mem::take(&mut self.lines);
        // What was said of the talk before is said anew, of the
        // talk before this stretch. No entry holds a line of that
        // kind (`held`), so a first line of it is never an entry's.
        let said = was.first().is_some_and(|line| line.kind == Kind::Missing);
        let held = was.iter().skip(usize::from(said)).cloned();
        let earlier = stretch.entries.iter().flat_map(lines);
        self.lines = first.into_iter().chain(earlier).chain(held).collect();
        self.lines != was
    }
}

/// The lines of the page `entry` holds, each naming it.
pub(super) fn lines(entry: &Entry) -> impl Iterator<Item = Line> + '_ {
    held(entry).into_iter().map(|(kind, text)| Line {
        kind,
        at: entry.id.clone(),
        text,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use crate::record::talk::Why;
    use crate::record::tests::{entries, said};
    use crate::wrote::{replied, typed};

    /// A stretch of `entries` with `before` it.
    fn stretch(held: &[Value], before: Before) -> Stretch {
        let entries = entries(held);
        Stretch { entries, before }
    }

    #[test]
    fn a_page_is_a_talk_s_newest_stretch_then_what_is_before_it_and_what_it_gains() {
        let mut page = Page::default();
        let newest = stretch(&[typed("e5", "Run the gate.")], Before::More);
        assert!(
            page.says(Said::Newest(newest)),
            "a newest stretch changes the page"
        );
        let coming = format!("Missing : {COMING}");
        assert_eq!(
            said(&page),
            [&coming, "Person e5: Run the gate."],
            "the newest stretch is said under what is before it",
        );

        let gained = entries(&[replied("e6", "It passed.")]);
        assert!(
            page.says(Said::Gained(gained)),
            "an entry's lines change the page"
        );
        let earlier = stretch(&[replied("e4", "Ready.")], Before::More);
        assert!(
            page.says(Said::Earlier(earlier)),
            "a stretch before changes the page"
        );
        assert_eq!(
            said(&page),
            [
                &coming,
                "Model e4: Ready.",
                "Person e5: Run the gate.",
                "Model e6: It passed.",
            ],
            "a stretch is put before the lines held and a gain after them",
        );

        let first = stretch(&[typed("e1", "Hello.")], Before::Nothing);
        assert!(
            page.says(Said::Earlier(first)),
            "the talk's first stretch changes the page"
        );
        assert_eq!(
            said(&page).first().map(String::as_str),
            Some("Person e1: Hello."),
            "a page read to the talk's first says nothing is before it",
        );
    }

    #[test]
    fn what_changes_no_line_is_said_to_have_changed_none() {
        let mut page = Page::default();
        let newest = stretch(&[typed("e5", "Run the gate.")], Before::More);
        page.says(Said::Newest(newest));
        let note = serde_json::json!({"type": "custom", "id": "e6", "customType": "standing"});
        assert!(
            !page.says(Said::Gained(entries(&[note]))),
            "an entry that holds nothing changes no line",
        );
        assert!(
            !page.says(Said::Resumed),
            "a talk read again with nothing gained changes no line",
        );
        assert!(
            !page.says(Said::Earlier(stretch(&[], Before::More))),
            "a stretch of nothing with more before it changes no line",
        );
        assert!(
            page.says(Said::Earlier(stretch(&[], Before::Missing))),
            "that the talk before is in no log here changes the first line",
        );
        let missing = format!("Missing : {MISSING}");
        let lines = [&missing, "Person e5: Run the gate."];
        assert_eq!(said(&page), lines, "what is said of the talk before");
        let unread = || Why::Unread("its log was cut short".to_owned());
        let unread = [Said::Stopped(unread()), Said::Lacked(unread())];
        let changed = unread.map(|said| page.says(said));
        assert_eq!(changed, [false; 2], "a talk that can't be read");
        let follows = !page.says(Said::Followed(true));
        assert!(follows, "that a node follows it changes no line");
    }

    #[test]
    fn a_talk_before_that_cannot_be_read_is_said_so_first_until_a_stretch_comes() {
        let mut page = Page::default();
        let newest = || stretch(&[typed("e5", "Run the gate.")], Before::More);
        page.says(Said::Newest(newest()));
        let first = |page: &Page| said(page).first().cloned().unwrap_or_default();
        assert!(!page.stalled(false), "one being read is said so already");
        assert!(page.stalled(true), "one that couldn't be changes the line");
        assert_eq!(first(&page), format!("Missing : {UNREAD}"), "it says so");
        assert!(!page.stalled(true), "said twice, it changes none");
        assert!(page.stalled(false), "read again, it says so");
        assert_eq!(first(&page), format!("Missing : {COMING}"), "as it was");
        page.stalled(true);
        let earlier = stretch(&[replied("e4", "Ready.")], Before::More);
        page.says(Said::Earlier(earlier));
        assert_eq!(first(&page), format!("Missing : {COMING}"), "a stretch");
        // A page that owes none of the talk before says neither.
        page.says(Said::Earlier(stretch(&[], Before::Missing)));
        assert!(!page.stalled(true), "a log nobody can give isn't owed");
        page.says(Said::Newest(stretch(
            &[typed("e9", "Go.")],
            Before::Nothing,
        )));
        assert!(!page.stalled(true), "nor a talk read to its first");
        assert_eq!(said(&page), ["Person e9: Go."], "no line of it");
    }

    #[test]
    fn a_newest_stretch_said_again_takes_the_place_of_every_line() {
        let mut page = Page::default();
        let newest = stretch(&[typed("e5", "Run the gate.")], Before::More);
        page.says(Said::Newest(newest));
        page.says(Said::Gained(entries(&[replied("e6", "It passed.")])));
        let anew = stretch(&[typed("e7", "Go back.")], Before::Nothing);
        assert!(
            page.says(Said::Newest(anew)),
            "a talk said anew changes the page"
        );
        assert_eq!(said(&page), ["Person e7: Go back."], "the page anew");
        let same = stretch(&[typed("e7", "Go back.")], Before::Nothing);
        assert!(
            !page.says(Said::Newest(same)),
            "a talk said anew as the page holds it changes no line",
        );
    }
}
