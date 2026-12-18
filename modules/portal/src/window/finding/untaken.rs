//! A to-do he said is done whose session has neither taken that
//! nor turned it back. Its row leaves the list as he says it and
//! is listed again a minute on where the node lists it still
//! (asking.rs), and sooner where another Done of its session's was
//! turned back. It came back reading as one he had never pressed:
//! a row that comes back says why, and this one said nothing.
//!
//! Its row says it now, over all else it says, with when he said
//! it by his machine's clock; and the journal is told once for each
//! to-do so listed again, with the seconds since his Done, so an
//! hour of them can be counted (journal/untaken.rs). The line is
//! left as it reads: the row is where he meets it.
//!
//! One is kept from his Done until its session takes it or turns
//! it back, or the node doesn't take it, each of which is said
//! already (taken.rs, turned.rs). It is the to-do as its session
//! said it then: one said anew since is no Done of his. Kept by
//! this window alone, while it runs.

use terminal_kit::local::Local;

use crate::looks::answer::Named;
use crate::looks::{Kind, Look};

/// How many are kept at once: the oldest gives way.
const MOST: usize = 32;

/// One Done of his that nothing has become of.
#[derive(Debug)]
struct Said {
    /// The to-do, by its key.
    key: String,
    /// What its session names it by, and at which saying.
    names: Option<Named>,
    /// What its session is called.
    by: String,
    /// When he said it, in seconds since 1970.
    at: i64,
    /// Whether the journal was told it is listed again.
    back: bool,
}

impl Said {
    /// Whether `look` is the to-do it was said of, as its session
    /// said it then: what names a to-do holds its key.
    fn of(&self, look: &Look) -> bool {
        self.names == look.offers.names
    }
}

/// The to-dos he said are done from this window that nothing has
/// become of.
#[derive(Debug, Default)]
pub(in crate::window) struct Untaken(Vec<Said>);

impl Untaken {
    /// Keeps that he said `todo` is done at `now`, in the place of
    /// any Done of it kept before; nothing of what is no to-do.
    pub(super) fn said(&mut self, todo: &Look, now: i64) {
        if todo.kind != Kind::ToDo {
            return;
        }
        self.0.retain(|said| said.key != todo.key);
        if self.0.len() == MOST {
            self.0.remove(0);
        }
        self.0.push(Said {
            key: todo.key.clone(),
            names: todo.offers.names.clone(),
            by: todo.by.clone(),
            at: now,
            back: false,
        });
    }

    /// Keeps no more of the to-do under `key`: its session took his
    /// Done or turned it back, or the node didn't take it.
    pub(super) fn settled(&mut self, key: &str) {
        self.0.retain(|said| said.key != key);
    }

    /// Says on each to-do among `looks`, which are those listed,
    /// that he said it is done and when, over what else it says of
    /// itself and a line apart from it.
    pub(super) fn said_on(&self, looks: &mut [Look], clock: impl Fn(i64) -> Option<Local>) {
        for look in looks {
            let Some(said) = self.0.iter().find(|said| said.of(look)) else {
                continue;
            };
            let at = clock(said.at).map(|at| format!(" at {:02}:{:02}", at.hour, at.minute));
            let at = at.unwrap_or_default();
            let line = format!("Said Done{at}: its session has not taken it yet");
            let told = &mut look.offers.told;
            let apart = (!told.is_empty()).then(String::new);
            told.splice(0..0, [line].into_iter().chain(apart));
        }
    }

    /// What its session is called and the seconds since his Done at
    /// `now`, for each to-do among `listed` that the journal hasn't
    /// been told is listed again: each is told of once.
    pub(super) fn backs<'a>(
        &mut self,
        listed: impl Iterator<Item = &'a Look>,
        now: i64,
    ) -> Vec<(String, i64)> {
        let mut backs = Vec::new();
        for look in listed {
            let unsaid = |said: &&mut Said| !said.back && said.of(look);
            if let Some(said) = self.0.iter_mut().find(unsaid) {
                said.back = true;
                backs.push((said.by.clone(), now.saturating_sub(said.at)));
            }
        }
        backs
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// Half past 01:02 on 14 December 2026, in seconds since 1970.
    const NOW: i64 = 1_797_210_150;

    /// A clock that reads every instant as nine minutes to noon.
    #[expect(clippy::unnecessary_wraps, reason = "a clock may read none")]
    fn clock(_: i64) -> Option<Local> {
        Some(Local {
            year: 2026,
            month: 12,
            day: 14,
            weekday: 1,
            hour: 11,
            minute: 51,
            second: 7,
        })
    }

    /// The to-do `id` of the mirror's quest, as its session says it
    /// the `saying`th time.
    fn todo(id: &str, saying: u64) -> Look {
        let item = json!({"quest": "QEST-1", "id": id, "done": "person", "said": saying,
            "title": "Sign in", "why": "Sign in to the registry."});
        let presence = json!({"quest": "QEST-1", "toDos": [item]});
        let session = json!({"key": "session:s2", "presence": presence});
        let cell = |_: &str| Some(("MIRROR".to_owned(), "The Mirror Builds".to_owned()));
        let mut all = crate::looks::todos::beside(Vec::new(), &[session], 0, cell);
        all.pop().expect("it waits on him")
    }

    #[test]
    fn a_to_do_listed_after_his_done_says_he_said_it_and_when_over_all_else() {
        let mut untaken = Untaken::default();
        untaken.said(&todo("sign-in", 2), NOW);
        let mut listed = [todo("sign-in", 2), todo("other", 1)];
        untaken.said_on(&mut listed, clock);
        let said = [
            "Said Done at 11:51: its session has not taken it yet",
            "",
            "Sign in to the registry.",
        ];
        assert_eq!(listed[0].offers.told, said, "what its row says");
        let other = ["Sign in to the registry."];
        assert_eq!(listed[1].offers.told, other, "one he never said done");
        // One that says nothing else has no line apart, and a clock
        // that reads no instant says no when.
        let mut bare = [todo("sign-in", 2)];
        bare[0].offers.told.clear();
        untaken.said_on(&mut bare, |_| None);
        let unclocked = ["Said Done: its session has not taken it yet"];
        assert_eq!(bare[0].offers.told, unclocked, "no when, nothing apart");
        // The same to-do said anew since is no Done of his.
        let mut anew = [todo("sign-in", 3)];
        untaken.said_on(&mut anew, clock);
        assert_eq!(anew[0].offers.told, other, "one said anew since");
    }

    #[test]
    fn one_settled_is_kept_no_more_and_a_done_said_again_takes_the_first_s_place() {
        let mut untaken = Untaken::default();
        untaken.said(&todo("sign-in", 2), NOW);
        untaken.said(&todo("other", 1), NOW);
        untaken.settled("to-do:QEST-1:sign-in");
        let keys: Vec<&str> = untaken.0.iter().map(|said| said.key.as_str()).collect();
        assert_eq!(keys, ["to-do:QEST-1:other"], "the one settled stayed");
        // Said again later, it is kept once, as he said it last.
        untaken.said(&todo("other", 4), NOW + 90);
        assert_eq!(untaken.0.len(), 1, "kept twice");
        assert_eq!(untaken.0[0].at, NOW + 90, "when he said it last");
        assert!(untaken.0[0].of(&todo("other", 4)), "as said then");
        // What is no to-do is no Done.
        let mut page = todo("page", 1);
        page.kind = Kind::Page;
        untaken.said(&page, NOW);
        assert_eq!(untaken.0.len(), 1, "a look took a place");
    }

    #[test]
    fn the_journal_is_told_once_of_each_listed_again_with_the_seconds_since() {
        let mut untaken = Untaken::default();
        untaken.said(&todo("sign-in", 2), NOW);
        untaken.said(&todo("other", 1), NOW + 5);
        let listed = [todo("sign-in", 2), todo("unsaid", 1)];
        let backs = untaken.backs(listed.iter(), NOW + 61);
        let mirror = ("The Mirror Builds".to_owned(), 61);
        assert_eq!(backs, [mirror], "the one listed again, and how long on");
        let again = untaken.backs(listed.iter(), NOW + 70);
        assert_eq!(again, [], "told of a second time");
        // One said done again is told of again when it next returns.
        untaken.said(&todo("sign-in", 2), NOW + 80);
        let backs = untaken.backs(listed.iter(), NOW + 150);
        assert_eq!(backs.len(), 1, "a second Done's return is untold");
        assert_eq!(backs[0].1, 70, "counted from the second");
    }

    #[test]
    fn the_oldest_gives_way_once_the_most_are_kept() {
        let mut untaken = Untaken::default();
        for nth in 0..=MOST {
            untaken.said(&todo(&format!("t{nth}"), 1), NOW);
        }
        assert_eq!(untaken.0.len(), MOST, "more are kept than the most");
        assert_eq!(untaken.0[0].key, "to-do:QEST-1:t1", "the oldest stayed");
    }
}
