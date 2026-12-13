//! How a followed watch stands: what the journal and its holder are told
//! as it goes away and answers again, judged apart from the socket so
//! each turn of it is held by a case with no daemon and no wait.
//!
//! The journal is bounded by what the watched daemon does, never by how
//! often: an end's words are said once while it stays away, and a watch
//! that ends within a minute of answering again says so once and then
//! nothing until it has answered for a minute, so a daemon that hangs up
//! on every watch fills no journal. Its holder is handed every going and
//! every return whatever the journal is told.

use std::time::{Duration, Instant};

/// What a followed watch came to, for a holder that asked to be told
/// (`follow_standing`): away, in the words the journal is told, when it
/// ends or can't be opened, once until it next answers; and answering,
/// at its first answer after that, handed ahead of the answer itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stood {
    /// It ended or couldn't be opened, in these words.
    Away(String),
    /// It answers again.
    Answers,
}

/// How long a watch answers before its next end is news again: one that
/// ends sooner is a daemon hanging up as it's asked, each two seconds.
pub const STEADY: Duration = Duration::from_secs(60);

/// What one turn of a watch's standing tells: a line for the journal,
/// less the watch's name, and what its holder is handed.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Told {
    /// What the journal is told, after the watch's name.
    pub line: Option<String>,
    /// What the watch's holder is handed, where it asked.
    pub stood: Option<Stood>,
}

/// How a followed watch stands, kept by the thread that follows it.
#[derive(Debug, Default)]
pub struct Standing {
    /// Whether it ended or couldn't be opened and hasn't answered since.
    away: bool,
    /// The words last said of its being away, said once until they change.
    said: Option<String>,
    /// When it last answered again after being away.
    since: Option<Instant>,
    /// Whether it ended within [`STEADY`] of answering again and said so:
    /// nothing more is said of it until it has answered that long.
    hushed: bool,
}

impl Standing {
    /// Takes an answer of the watch at `now`: its first after being away
    /// is said and handed on, and a hushed one that has answered for
    /// [`STEADY`] says that its ends are said again.
    pub fn answered(&mut self, now: Instant) -> Told {
        if self.away {
            self.away = false;
            self.since = Some(now);
            let line = (!self.hushed).then(|| "answers again".to_owned());
            return Told {
                line,
                stood: Some(Stood::Answers),
            };
        }
        if self.hushed && !self.brief(now) {
            self.hushed = false;
            let line = "has answered for a minute, so its ends are said again";
            return Told {
                line: Some(line.to_owned()),
                stood: None,
            };
        }
        Told::default()
    }

    /// Takes the watch's going away at `now`, `how` being its end's or
    /// its refused opening's words: said once while it stays away, until
    /// they change, and handed on at the first.
    pub fn went(&mut self, how: String, now: Instant) -> Told {
        if self.away {
            let news = !self.hushed && self.said.as_deref() != Some(how.as_str());
            if news {
                self.said = Some(how.clone());
            }
            return Told {
                line: news.then_some(how),
                stood: None,
            };
        }
        self.away = true;
        let line = if !self.brief(now) {
            self.hushed = false;
            self.said = Some(how.clone());
            Some(how.clone())
        } else if self.hushed {
            None
        } else {
            self.hushed = true;
            Some(format!(
                "{how}, within a minute of answering again, so no more is said of it until it \
                 has answered for a minute"
            ))
        };
        Told {
            line,
            stood: Some(Stood::Away(how)),
        }
    }

    /// Whether it answered again less than [`STEADY`] before `now`.
    fn brief(&self, now: Instant) -> bool {
        self.since
            .is_some_and(|at| now.saturating_duration_since(at) < STEADY)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HUNG_UP: &str = "ended: the daemon hung up";
    const SHUT: &str = "can't be opened: Connection refused (os error 111)";
    /// A millisecond under [`STEADY`].
    const UNDER: Duration = Duration::from_millis(59_999);

    fn away(how: &str) -> Stood {
        Stood::Away(how.to_owned())
    }

    fn told(line: Option<&str>, stood: Option<Stood>) -> Told {
        Told {
            line: line.map(str::to_owned),
            stood,
        }
    }

    #[test]
    fn an_end_is_said_and_handed_once_and_its_words_once_until_they_change() {
        let now = Instant::now();
        let mut standing = Standing::default();
        assert_eq!(standing.answered(now), Told::default(), "a first answer");
        let first = standing.went(HUNG_UP.to_owned(), now);
        assert_eq!(first, told(Some(HUNG_UP), Some(away(HUNG_UP))));
        let same = standing.went(HUNG_UP.to_owned(), now);
        assert_eq!(same, Told::default(), "its first words again");
        let shut = standing.went(SHUT.to_owned(), now);
        assert_eq!(shut, told(Some(SHUT), None), "other words");
        for _ in 0..3 {
            let again = standing.went(SHUT.to_owned(), now);
            assert_eq!(again, Told::default(), "the same words, still away");
        }
        let back = standing.went(HUNG_UP.to_owned(), now);
        assert_eq!(back, told(Some(HUNG_UP), None), "its words changed back");
    }

    #[test]
    fn a_watch_never_opened_is_said_and_handed_as_away() {
        let mut standing = Standing::default();
        let shut = standing.went(SHUT.to_owned(), Instant::now());
        assert_eq!(shut, told(Some(SHUT), Some(away(SHUT))));
    }

    #[test]
    fn its_first_answer_after_being_away_is_said_and_handed_once() {
        let now = Instant::now();
        let mut standing = Standing::default();
        standing.went(SHUT.to_owned(), now);
        let back = standing.answered(now);
        assert_eq!(back, told(Some("answers again"), Some(Stood::Answers)));
        assert_eq!(standing.answered(now), Told::default(), "its next answer");
    }

    #[test]
    fn an_end_after_a_minute_of_answering_is_said_again_in_the_same_words() {
        let start = Instant::now();
        let mut standing = Standing::default();
        standing.went(HUNG_UP.to_owned(), start);
        standing.answered(start);
        let later = standing.went(HUNG_UP.to_owned(), start + STEADY);
        assert_eq!(later, told(Some(HUNG_UP), Some(away(HUNG_UP))));
    }

    #[test]
    fn an_end_within_a_minute_of_answering_again_says_so_once_and_then_no_more() {
        let start = Instant::now();
        let soon = start + UNDER;
        let mut standing = Standing::default();
        standing.went(HUNG_UP.to_owned(), start);
        standing.answered(start);
        let closing = standing.went(HUNG_UP.to_owned(), soon);
        let words = "ended: the daemon hung up, within a minute of answering again, so no more \
                     is said of it until it has answered for a minute";
        assert_eq!(closing, told(Some(words), Some(away(HUNG_UP))));
        let shut = standing.went(SHUT.to_owned(), soon);
        assert_eq!(shut, Told::default(), "other words, hushed");
        for _ in 0..3 {
            let back = standing.answered(soon);
            assert_eq!(back, told(None, Some(Stood::Answers)), "hushed");
            let gone = standing.went(HUNG_UP.to_owned(), soon);
            assert_eq!(gone, told(None, Some(away(HUNG_UP))), "hushed");
        }
    }

    #[test]
    fn a_hushed_watch_that_answers_for_a_minute_says_so_and_its_next_end_is_said() {
        let start = Instant::now();
        let mut standing = Standing::default();
        standing.went(HUNG_UP.to_owned(), start);
        standing.answered(start);
        standing.went(HUNG_UP.to_owned(), start);
        standing.answered(start);
        let soon = standing.answered(start + UNDER);
        assert_eq!(soon, Told::default(), "under a minute");
        let steady = standing.answered(start + STEADY);
        let words = "has answered for a minute, so its ends are said again";
        assert_eq!(steady, told(Some(words), None));
        assert_eq!(standing.answered(start + STEADY), Told::default(), "once");
        let ended = standing.went(HUNG_UP.to_owned(), start + STEADY);
        assert_eq!(ended, told(Some(HUNG_UP), Some(away(HUNG_UP))));
    }

    #[test]
    fn a_hushed_watch_whose_end_comes_after_a_minute_with_no_answer_between_is_said() {
        let start = Instant::now();
        let mut standing = Standing::default();
        standing.went(HUNG_UP.to_owned(), start);
        standing.answered(start);
        standing.went(HUNG_UP.to_owned(), start);
        standing.answered(start);
        let ended = standing.went(HUNG_UP.to_owned(), start + STEADY);
        assert_eq!(ended, told(Some(HUNG_UP), Some(away(HUNG_UP))));
    }
}
