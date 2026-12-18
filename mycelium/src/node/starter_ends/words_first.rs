//! A starter's end asks the lane's session for its own words first.
//!
//! A cell that ends a lane it started ends a hold, and a hold ended
//! is signalled: the session in it writes nothing more. So what that
//! session learnt and what it left undone, which a session ending
//! with its hypha is asked for, went unsaid, and a lane of hundreds
//! of turns left nothing a later cell reads. The node holding the
//! lane says that ask itself, as one question to the session in
//! the hold, running or parked, before it ends the hold for the
//! cell that started it, and waits until that session's presence
//! says a turn ended after the ask, [`WITHIN`] at the most, or
//! [`TURN`] more where that session is in a turn then
//! ([`Shared::words_first`]). Then the hold ends as it did.
//!
//! The question's second line opens as the harness's own ask does
//! and its third is that ask's `necromass:` line, word for word:
//! whatever reads a session's log for who asked its end reads that
//! opening at a line's start, and for the words it left a line that
//! opens `necromass:`. So the question opens with a line of its
//! own, and nothing a mesh lays before a message's words stands
//! before the opening.
//!
//! Nothing is asked where nothing would answer or nothing is there
//! to say: no session is in the hold, running or parked; its
//! session parked paused, which no message wakes; its session's
//! presence says its hypha has ended, so it was asked as that
//! ended; or the hold began under [`BRIEF`] ago and its session's
//! presence lists no landing, a start put right. The person's end
//! and a session's end of its own hold ask nothing: the one is
//! theirs to make at once, and the other says its words before it
//! asks.

use std::path::PathBuf;
use std::time::Duration;

use super::super::{Shared, end_asked, idle, parked_presence, peer};
use crate::hold;
use crate::hold::end::{Asker, Ending};
use crate::hold::words::{TURN, WITHIN};
use crate::record::{Intent, Session, State};
use crate::store::Store;
use crate::wire::Draft;

/// How often the node looks at whether the session it asked has
/// ended a turn since, where nothing told it its sessions changed.
#[cfg(not(test))]
const EVERY: Duration = Duration::from_secs(1);

/// As above, cut so a case's wait is over in a few looks.
#[cfg(test)]
const EVERY: Duration = Duration::from_millis(5);

/// How young a hold is whose session, listing no landing, is asked
/// nothing: a start put right has nothing to say.
const BRIEF: jiff::SignedDuration = jiff::SignedDuration::from_secs(600);

// The question says its wait in words, so the two move together.
#[cfg(not(test))]
const _: () = assert!(
    WITHIN.as_secs() + TURN.as_secs() == 240,
    "the question says four minutes at the most, so its waits come to 240 s"
);

/// A session asked for its own words, and when.
struct Asked {
    /// Its id.
    session: String,
    /// When it was asked.
    when: jiff::Timestamp,
}

/// What the session in a hold `cell` started is asked on `machine`
/// before that hold is ended for `cell`.
fn question(cell: &str, machine: &str) -> String {
    format!(
        "{machine}'s node, for {cell}, which started this session:\n\
         This session is being ended ({cell}, which started it, through {machine}'s node). \
         Before it ends, leave your necromass for the next cell on this hypha: write this \
         alone on one line of your reply's text, as one-line JSON, not in a tool call:\n\
         necromass: {{\"learnt\": [...], \"undone\": [...]}}\n\
         At most 5 learnt and 3 undone, each under 300 characters: what you learnt that the \
         next cell can't read from the code or the journal, and what you leave undone with \
         where it stands. Write that line and stop: {machine}'s node ends this session once \
         this turn is over, or in four minutes at the most, whether or not the line is \
         written. It is put as a question only so that it starts your turn: the line is \
         its answer, and no message is owed."
    )
}

impl<S: Store> Shared<S> {
    /// Ends the hold `held` in `folder` for `asker`, whose word `own`
    /// says came from inside it ([`end_asked`]), away from the
    /// node's own work: for a cell that started it, only once its
    /// session was asked for its own words ([`Self::words_first`]).
    ///
    /// # Errors
    ///
    /// When the end stopped or the hold didn't end, in words.
    pub(in crate::node) async fn ended_asked(
        &self,
        folder: PathBuf,
        held: &str,
        asker: Asker,
        own: bool,
    ) -> Result<Ending, String> {
        if let (Asker::Session(cell), false) = (&asker, own) {
            self.words_first(held, cell).await;
        }
        let id = held.to_owned();
        tokio::task::spawn_blocking(move || end_asked(&folder, &id, &asker, own))
            .await
            .map_err(|error| format!("its end stopped: {error}"))?
            .map_err(|error| format!("{held} didn't end: {error}"))
    }

    /// Asks the session in `held`, held here, for its own words,
    /// as `cell`, whose start the hold is, is about to have it
    /// ended, and comes back once that session has ended a turn
    /// since or [`WITHIN`] is over, [`TURN`] more where it is in a
    /// turn then, or at once where it asks nothing
    /// ([`Self::asks_words`]). The log says which. It looks
    /// as the node's sessions change, and each [`EVERY`] all the
    /// same, and holds nothing of the node between its looks.
    pub(in crate::node) async fn words_first(&self, held: &str, cell: &str) {
        // Before the question, so a change it brings is not missed.
        let mut told = self.said.sessions.subscribe();
        let asked = match self.asks_words(held, cell) {
            Ok(asked) => asked,
            Err(why) => {
                said!(
                    "{held}, held here, is ended for {cell} with its session not asked for \
                     its own words: {why}"
                );
                return;
            }
        };
        let session = &asked.session;
        said!(
            "asked {session} in {held}, held here, for its own words before {held} is ended \
             for {cell}, whose start it is"
        );
        let (mut until, mut within) = (tokio::time::Instant::now() + WITHIN, WITHIN);
        loop {
            if self.ended_a_turn(&asked) {
                said!(
                    "{session} in {held} ended a turn after it was asked for its own words, \
                     so {held} is ended for {cell} now"
                );
                return;
            }
            if tokio::time::Instant::now() >= until {
                if within == WITHIN && self.in_a_turn(&asked) {
                    said!(
                        "{session} in {held} is in a turn {} s after it was asked for its \
                         own words, so {held} is ended for {cell} once that turn is over, \
                         or {} s on",
                        WITHIN.as_secs(),
                        TURN.as_secs()
                    );
                    (until, within) = (until + TURN, WITHIN + TURN);
                    continue;
                }
                said!(
                    "{session} in {held} ended no turn within {} s of being asked for its \
                     own words, so {held} is ended for {cell} all the same",
                    within.as_secs()
                );
                return;
            }
            // A watch nothing tells any more answers at once, so the
            // look waits out its time itself.
            if let Ok(Err(_)) = tokio::time::timeout(EVERY, told.changed()).await {
                tokio::time::sleep(EVERY).await;
            }
        }
    }

    /// Says the question to the session in `held`, one that runs
    /// before one parked there, for `cell`, and gives which session
    /// that is and when it was asked.
    ///
    /// # Errors
    ///
    /// Why nothing was asked: no session is in the hold, its
    /// session parked paused or says its hypha has ended, the hold
    /// is a start put right, or the question couldn't be said.
    fn asks_words(&self, held: &str, cell: &str) -> Result<Asked, String> {
        let sessions = self.lock().state.sessions();
        let here =
            |one: &&Session| one.machine == self.machine && one.held.as_deref() == Some(held);
        let runs = |one: &&Session| matches!(one.state, State::Busy | State::Idle);
        let within = || sessions.iter().filter(here);
        let parked = || within().find(|one| parked_presence(one));
        let Some(session) = within().find(runs).or_else(parked) else {
            return Err("no session is in it".to_owned());
        };
        if parked_presence(session) && session.presence["paused"] == true {
            return Err("its session parked paused, which no message wakes".to_owned());
        }
        // The harness's words for a hypha that has ended.
        let status = session.presence["questInfo"]["status"].as_str();
        if matches!(status, Some("concluded" | "retired")) {
            return Err("its session's presence says its hypha has ended".to_owned());
        }
        let now = jiff::Timestamp::now();
        let began = hold::held(&self.held)
            .into_iter()
            .find(|one| one.id == held)
            .and_then(|one| one.since.parse::<jiff::Timestamp>().ok());
        let brief = began.is_some_and(|began| now.duration_since(began) < BRIEF);
        if brief && session.landings.is_empty() {
            return Err(format!(
                "it began under {} s ago and its session's presence lists no landing",
                BRIEF.as_secs()
            ));
        }
        let draft = peer(&session.address).map(|to| Draft {
            from: self.speaker(),
            groups: vec![to],
            intent: Some(Intent::Question),
            text: question(cell, &self.machine),
            re: None,
            realm: None,
            proposes: false,
        });
        draft
            .and_then(|draft| self.say(&draft))
            .map_err(|error| format!("the question couldn't be said: {error}"))?;
        Ok(Asked {
            session: session.id.clone(),
            when: now,
        })
    }

    /// Whether the session `asked` names is in a turn, as its
    /// presence says.
    fn in_a_turn(&self, asked: &Asked) -> bool {
        let sessions = self.lock().state.sessions();
        let mut named = sessions.iter().filter(|one| one.id == asked.session);
        named.any(|one| one.state == State::Busy)
    }

    /// Whether the session `asked` names stands idle, or parked
    /// again, on a turn that ended at or after it was asked, as its
    /// presence says.
    fn ended_a_turn(&self, asked: &Asked) -> bool {
        let sessions = self.lock().state.sessions();
        sessions.iter().any(|one| {
            one.id == asked.session
                && (one.state == State::Idle || parked_presence(one))
                && idle::idle_since(one).is_some_and(|ended| ended >= asked.when)
        })
    }
}
