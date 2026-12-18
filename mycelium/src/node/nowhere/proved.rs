//! What the end of a link that runs apart from this node asks and
//! says of the lines whose sender a node proved.
//!
//! A node keeps which lines it proved in its memory alone
//! ([`crate::store::leaves`]), and the end of a link another
//! machine dialled is a process of its own that holds none of it.
//! By its own memory that end can neither send the key for a line
//! its node proved nor have its node keep a line it took with the
//! key, and every link has one such end. So it asks which lines
//! this node keeps as proved, which anyone may ask
//! ([`Shared::proved_asked`]), and says which lines it took so
//! before it keeps one ([`Shared::took_proved`]).
//!
//! That second word widens whom this node believes, so it is taken
//! as a word of how lines fare is: only from the process proved the
//! end of this node's link with the machine it names
//! ([`Shared::end_of`]). It is taken only of a line this machine
//! holds no copy of, as a link of the node's own takes one, and
//! what it names is kept in a share of its own, so no far end
//! pushes out a line this node proved itself.

use tokio::time::Instant;

use super::{Ender, ID_MOST, NAME_MOST, REFUSAL_SAID_EVERY, Watched};
use crate::node::Shared;
use crate::store::{self, Store};
use crate::wire::{self, PROVED_MOST, Reply, Response};

/// The refusal of a word `of` a link with `machine`, as «how lines
/// fare with», from a process that `why` says isn't proved its
/// link's end. The log says one in [`REFUSAL_SAID_EVERY`], as
/// `watched` keeps, and so one cause.
pub(super) fn refused_word(
    of: &str,
    machine: &str,
    why: &str,
    now: Instant,
    watched: &mut Watched,
) -> String {
    let named = match store::folders::safe(machine) {
        Ok(named) if named.len() <= NAME_MOST => named,
        _ => "a machine by no mesh name",
    };
    let refusal = format!("the process that said {of} {named} {why}, so its word is not taken");
    let lately = |said: Instant| now.saturating_duration_since(said) < REFUSAL_SAID_EVERY;
    if !watched.refused.is_some_and(lately) {
        watched.refused = Some(now);
        said!("mycelium: {refusal}; said of one an hour, whatever the causes of the rest");
    }
    refusal
}

/// The refusal by the node of `here` of an ask or a word that
/// names `named` lines, more than [`PROVED_MOST`].
fn past_the_most(here: &str, named: usize) -> String {
    format!(
        "{here} reads {PROVED_MOST} lines at most in one ask of the lines a node proved, and \
         this names {named}: name them {PROVED_MOST} an ask"
    )
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// The process asking, where it is proved the end of this
    /// node's link with `machine` that runs apart from it
    /// ([`Self::says_as_end_of`]). It is proved apart from the
    /// node's one thread and before any lock is taken: it is files,
    /// as many as the asker opened.
    ///
    /// # Errors
    ///
    /// Why it isn't, in words that follow what [`refused_word`]
    /// says of the process and the machine.
    pub(super) async fn end_of(&self, machine: &str) -> Result<Ender, String> {
        let ((by, claims, _), unlisted) =
            (self.judged_noting().await).map_err(|why| format!("couldn't be judged: {why}"))?;
        let (shared, with) = (self.clone(), machine.to_owned());
        let says = move || shared.says_as_end_of(&with, by, &claims, unlisted.as_ref());
        tokio::task::spawn_blocking(says)
            .await
            .unwrap_or_else(|error| Err(format!("couldn't be judged: {error}")))
    }

    /// Which of the lines `asked` of this node keeps as proved, in
    /// the words each is named by
    /// ([`store::leaves::Marks::keeps`]), by their ids: answered
    /// from its memory alone, to whoever asks, since it says of a
    /// line only what the key says to any reader of it.
    ///
    /// # Errors
    ///
    /// Where more than [`PROVED_MOST`] lines are asked of.
    pub(in crate::node) fn proved_asked(&self, asked: &wire::Proved) -> Reply {
        if asked.lines.len() > PROVED_MOST {
            return Err(past_the_most(&self.machine, asked.lines.len()));
        }
        let marks = self.store.marks();
        let kept = (asked.lines.iter()).filter(|(id, words)| marks.keeps(id, words));
        Ok(Response::Proved(kept.map(|(id, _)| id.clone()).collect()))
    }

    /// Takes the `word` of the process asking, as the end of a link
    /// with the machine it names that runs apart from this node, of
    /// the lines it took as proved from the node at that link's
    /// other end: each is kept as a link of this node's own keeps
    /// one it took so ([`store::leaves::Marks::took`]), in this
    /// node's memory alone. A line this machine holds a copy of is
    /// passed over, since what that end heard says nothing of the
    /// file kept here, and so is one by no id a file is kept by.
    ///
    /// # Errors
    ///
    /// When the process asking isn't proved the end of that
    /// machine's link ([`Self::end_of`]), which the log says once
    /// in [`REFUSAL_SAID_EVERY`], or the word names more than
    /// [`PROVED_MOST`] lines.
    pub(in crate::node) async fn took_proved(&self, word: wire::TookProved) -> Reply {
        let (machine, lines) = (word.machine, word.lines);
        if lines.len() > PROVED_MOST {
            return Err(past_the_most(&self.machine, lines.len()));
        }
        if let Err(why) = self.end_of(&machine).await {
            let mut watched = self
                .nowhere
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let of = "which lines it took as proved from";
            return Err(refused_word(
                of,
                &machine,
                &why,
                Instant::now(),
                &mut watched,
            ));
        }
        // Read apart from the node's one thread: each is a file.
        let store = self.store.clone();
        let kept = tokio::task::spawn_blocking(move || {
            for (id, words) in &lines {
                let named = id.len() <= ID_MOST && store::folders::safe(id).is_ok();
                if named && store.message(id).is_none() {
                    store.marks().took(id, words);
                }
            }
        });
        let here = &self.machine;
        kept.await.map_err(|error| {
            format!("{here} couldn't read which of those lines it holds: {error}; say them again")
        })?;
        Ok(Response::Noted)
    }
}
