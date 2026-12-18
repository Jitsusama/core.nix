//! What a model is writing now, as lines of the page before the
//! log holds them.
//!
//! A talk's read says the message its session writes now, as far
//! as it is written (`talk::Writing`), and the page holds its
//! lines after the last entry's: so he reads a reply as it comes,
//! where the page stood still until the whole of it was in the
//! log. Only the lines it has ended are held. The line being
//! written changes at every word, and a terminal that was written
//! a row can't be written it otherwise without the page whole
//! (`Shown::write`), which takes whoever reads it from his lines.
//!
//! For the same reason those lines only ever gain. What is said
//! written next is held where it carries on from them, and is no
//! line where it doesn't: a message cut to its newest words, or
//! another begun before the first one's entry came. They stand as
//! they are until an entry comes. That the message is written no
//! more changes none of them: its entry comes with the same words.
//!
//! Where the entry that comes begins with them, they are its own
//! and nothing of the page changes but what the entry holds more:
//! its lines keep the name those were written under
//! (`Line::at`), so the terminal is written what follows them
//! and no row again. An entry that begins otherwise, or one that
//! came between, takes their place, and the page is written whole
//! once, as it is where he went back in the talk.

use super::said::lines;
use super::talk::Entry;
use super::{Kind, Line, Page, said};

impl Page {
    /// Takes the message its session writes now, `text` so far,
    /// and says whether the page's lines changed: they gain each
    /// line of it that is ended, where those carry on from the
    /// ones held of it.
    pub(super) fn writes(&mut self, text: &str) -> bool {
        let ended = text.rsplit_once('\n').map_or("", |(ended, _)| ended);
        let ended = said(Kind::Model, ended);
        let held = &self.lines[self.lines.len() - self.ahead..];
        let same = |((_, text), held): (&(Kind, String), &Line)| *text == held.text;
        if ended.len() <= held.len() || !ended.iter().zip(held).all(same) {
            return false;
        }
        if self.ahead == 0 {
            self.named += 1;
        }
        let at = format!("written ahead {}", self.named);
        let gained = ended.into_iter().skip(self.ahead);
        let gained = gained.map(|(kind, text)| Line {
            kind,
            at: at.clone(),
            text,
        });
        let before = self.lines.len() - self.ahead;
        self.lines.extend(gained);
        self.ahead = self.lines.len() - before;
        true
    }

    /// Takes the `entries` its talk gained, and says whether the
    /// page's lines changed. The lines held of a message being
    /// written are the first entry's where its lines begin with
    /// them, and give way to what came where they don't. Entries
    /// that hold no line, as the harness's notes of a session
    /// are, change nothing.
    pub(super) fn gains(&mut self, entries: &[Entry]) -> bool {
        let mut gained: Vec<Line> = entries.iter().flat_map(lines).collect();
        let Some(first) = gained.first().map(|line| line.at.clone()) else {
            return false;
        };
        let ahead = self.lines.split_off(self.lines.len() - self.ahead);
        self.ahead = 0;
        let own = |(ahead, line): (&Line, &Line)| {
            line.at == first && ahead.kind == line.kind && ahead.text == line.text
        };
        let lands = ahead.len() <= gained.len() && ahead.iter().zip(&gained).all(own);
        if let Some(named) = ahead.first().filter(|_| lands) {
            for line in gained.iter_mut().filter(|line| line.at == first) {
                line.at.clone_from(&named.at);
            }
        }
        let changed = gained != ahead;
        self.lines.extend(gained);
        changed
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::record::talk::{Before, Said, Stretch, Writing};
    use crate::record::tests::{entries, said as lines_of};
    use crate::record::{Inks, Shown};
    use crate::wrote::{replied, typed};

    /// What the terminal `shown` stands for is written of `page`
    /// after what it was written already.
    fn rows(shown: &mut Shown, page: &Page) -> String {
        let mut out = Vec::new();
        let wrote = shown.write(page, &Inks::NUMBERED, &mut out);
        assert!(wrote.is_ok(), "a page is written: {wrote:?}");
        String::from_utf8_lossy(&out).into_owned()
    }

    /// The page told that its session writes `text` so far, and
    /// whether its lines changed.
    fn writes(page: &mut Page, text: &str) -> bool {
        page.says(Said::Writing(Writing::SoFar(text.to_owned())))
    }

    /// A page of one thing he typed.
    fn asked() -> Page {
        let mut page = Page::default();
        page.says(Said::Gained(entries(&[typed("e1", "Run the gate")])));
        page
    }

    /// What clears a terminal for a page written whole.
    const CLEARS: &str = "\u{1b}[2J";

    #[test]
    fn each_line_a_message_has_ended_is_a_line_of_the_page_and_the_one_being_written_is_none() {
        let mut page = asked();
        assert!(!writes(&mut page, "It pas"), "no line is ended yet");
        assert_eq!(lines_of(&page).len(), 1, "his alone: {page:?}");
        assert!(writes(&mut page, "It passed.\n\nThe log"), "one ended");
        let held = [
            "Person e1: Run the gate",
            "Model written ahead 1: It passed.",
        ];
        assert_eq!(lines_of(&page), held, "the line that ended");
        assert!(!writes(&mut page, "It passed.\n\nThe log says"), "the same");
        assert!(
            writes(&mut page, "It passed.\n\nThe log says so.\n"),
            "more"
        );
        let more = [
            "Person e1: Run the gate",
            "Model written ahead 1: It passed.",
            "Model written ahead 1: ",
            "Model written ahead 1: The log says so.",
        ];
        assert_eq!(lines_of(&page), more, "what it gained, a blank line kept");
    }

    #[test]
    fn what_is_written_next_is_held_only_where_it_carries_on_from_the_lines_held() {
        let mut page = asked();
        writes(&mut page, "One\nTwo\nThr");
        let held = lines_of(&page);
        // A long message is said as its newest words alone, and
        // another may begin before the first one's entry came.
        assert!(!writes(&mut page, "Two\nThree\nFour\n"), "cut at its start");
        assert!(!writes(&mut page, "Another\nmessage\nwhole\n"), "another");
        assert!(!writes(&mut page, "One\n"), "less than was held");
        assert_eq!(lines_of(&page), held, "the lines held stand");
        assert!(!page.says(Said::Writing(Writing::Gone)), "written no more");
        assert_eq!(lines_of(&page), held, "and stand once it is gone");
    }

    #[test]
    fn the_entry_of_a_message_read_ahead_takes_its_lines_and_no_row_is_written_again() {
        let (mut page, mut shown) = (asked(), Shown::default());
        rows(&mut shown, &page);
        writes(&mut page, "It passed.\n```\nmake ga");
        let first = rows(&mut shown, &page);
        assert!(first.contains("It passed."), "the line ended: {first:?}");
        writes(&mut page, "It passed.\n```\nmake gate\n```\nDo");
        let second = rows(&mut shown, &page);
        assert!(second.contains("make gate"), "what it gained: {second:?}");
        let whole = "It passed.\n```\nmake gate\n```\nDone.";
        let landed = entries(&[replied("e2", whole), typed("e3", "Thanks")]);
        assert!(page.says(Said::Gained(landed)), "the entry holds more");
        let last = rows(&mut shown, &page);
        assert!(last.contains("Done."), "the rest of it: {last:?}");
        assert!(last.contains("Thanks"), "and what came after: {last:?}");
        let again = [&first, &second, &last].map(|rows| rows.contains(CLEARS));
        assert_eq!(again, [false; 3], "the terminal was cleared");
        assert!(!last.contains("It passed."), "a row again: {last:?}");
        // The page reads as one written whole of the same talk,
        // row for row: a fence is ended at its entry's end.
        let (mut at_once, mut fresh) = (asked(), Shown::default());
        let landed = entries(&[replied("e2", whole), typed("e3", "Thanks")]);
        at_once.says(Said::Gained(landed));
        let written = format!(
            "{}{first}{second}{last}",
            rows(&mut Shown::default(), &asked())
        );
        assert_eq!(written, rows(&mut fresh, &at_once), "as written whole");
        // The next message is read ahead under a name of its own.
        assert!(writes(&mut page, "Glad to.\n"), "the next message");
        let named = lines_of(&page).pop();
        let next = Some("Model written ahead 2: Glad to.");
        assert_eq!(named.as_deref(), next, "a name of its own");
    }

    #[test]
    fn an_entry_that_begins_otherwise_takes_the_place_of_the_lines_read_ahead() {
        let (mut page, mut shown) = (asked(), Shown::default());
        writes(&mut page, "It passed.\nThe log");
        rows(&mut shown, &page);
        // A peer's word came into the log before the message did.
        let heard = json!({"type": "custom_message", "id": "e2", "customType": "mesh",
            "content": "A peer says the gate is busy", "display": true});
        let came = entries(&[heard]);
        assert_eq!(came.len(), 1, "the stand-in is an entry: {came:?}");
        assert!(page.says(Said::Gained(came)), "it changed the page");
        let held = lines_of(&page);
        assert_eq!(held.len(), 2, "his, and what was heard: {held:?}");
        assert!(rows(&mut shown, &page).contains(CLEARS), "written whole");
        // The message is read ahead again, after what came.
        assert!(writes(&mut page, "It passed.\nThe log"), "held again");
        let landed = entries(&[replied("e3", "It failed.\nThe log says so.")]);
        assert!(page.says(Said::Gained(landed)), "another message came");
        let now = lines_of(&page);
        assert_eq!(now.len(), 4, "the entry's lines alone: {now:?}");
        assert_eq!(now[2], "Model e3: It failed.", "by its own name");
    }

    #[test]
    fn entries_that_hold_no_line_and_a_talk_said_anew_leave_no_line_out_of_place() {
        let mut page = asked();
        writes(&mut page, "It passed.\nThe log");
        let note = json!({"type": "custom", "id": "e2", "customType": "note"});
        assert!(!page.says(Said::Gained(entries(&[note]))), "a note");
        assert_eq!(lines_of(&page).len(), 2, "the line read ahead stands");
        // The talk is said anew: all it held gives way, and what
        // is written is held again from its first line.
        let entries = entries(&[typed("e1", "Run the gate")]);
        let before = Before::Nothing;
        page.says(Said::Newest(Stretch { entries, before }));
        assert_eq!(lines_of(&page), ["Person e1: Run the gate"], "anew");
        assert!(writes(&mut page, "It passed.\nThe log"), "held again");
        let earlier = Stretch {
            entries: Vec::new(),
            before: Before::Missing,
        };
        page.says(Said::Earlier(earlier));
        let last = lines_of(&page).pop();
        let held = Some("Model written ahead 2: It passed.");
        assert_eq!(last.as_deref(), held, "what came before moves none");
        assert!(
            writes(&mut page, "It passed.\nThe log says so.\n"),
            "and on"
        );
    }
}
