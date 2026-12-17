//! What a link's end says of the files it takes from its worker:
//! one line a minute at the most.
//!
//! A machine that made many workers takes a file from one each time
//! a session there adds a line to its journey, hundreds in an hour,
//! and a line of the log for each is an entry of the machine's
//! journal for each. So a file taken is said as it is taken only
//! where this end said none inside [`TOOK_EVERY`]. Those taken
//! before that has passed are counted, and said as one line once it
//! has, at the next file taken or the next look, whichever comes
//! first: how many, and the first of them named as a single one is.

use std::time::{Duration, Instant};

use super::Exchange;
use super::rests::now;

/// How long a link's end goes between two lines of what it took
/// from its worker, at the least.
pub(super) const TOOK_EVERY: Duration = Duration::from_secs(60);

/// What a link's end took from its worker and has yet to say.
#[derive(Debug, Default)]
pub(super) struct TookSaid {
    /// How many files it took since the line it last said.
    unsaid: usize,
    /// The first of them as the line names it: the file, its quest
    /// and how the worker was given that quest.
    first: Option<(String, String, &'static str)>,
    /// When it last said a line.
    said: Option<Instant>,
}

impl Exchange {
    /// Counts file `key` of quest `id` as taken from this link's
    /// worker, and says what is counted where a line is due
    /// ([`Self::says_took`]).
    pub(super) fn took_file(&mut self, id: &str, key: &str) {
        let how = self.given_how(id);
        self.rest.took.unsaid += 1;
        if self.rest.took.first.is_none() {
            self.rest.took.first = Some((key.to_owned(), id.to_owned(), how));
        }
        self.says_took(now());
    }

    /// Says at `at` what this end took from its worker and has yet
    /// to say, where it took any and [`TOOK_EVERY`] has passed since
    /// its last such line: one file as itself, more as how many with
    /// the first named.
    pub(super) fn says_took(&mut self, at: Instant) {
        let since = |said: Instant| at.saturating_duration_since(said);
        if (self.rest.took.said).is_some_and(|said| since(said) < TOOK_EVERY) {
            return;
        }
        let Some((key, id, how)) = self.rest.took.first.take() else {
            return;
        };
        let files = std::mem::take(&mut self.rest.took.unsaid);
        self.rest.took.said = Some(at);
        let key = crate::declared::controls_escaped(&key);
        let id = crate::declared::controls_escaped(&id);
        if files == 1 {
            said!("took {key} of {id} from {}, {how}", self.other);
            return;
        }
        said!(
            "took {files} files from {} since this end last said what it took, {}s ago or \
             more, the first {key} of {id}, {} being {how}",
            self.other,
            TOOK_EVERY.as_secs(),
            self.other
        );
    }
}
