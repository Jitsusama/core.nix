//! The proof that a start's session lives: a sprout answers words to
//! join only a session present, and says why none is.

use std::time::Duration;

use super::{Shared, shown_by};
use crate::hold;
use crate::store::Store;
use crate::wire::{Reply, Response, Started};

impl<S: Store> Shared<S> {
    /// `started`, once a session of it is present within `patience`, as
    /// the presences of the machine it started on say, so a sprout gives
    /// words to join only a session that lives; otherwise why none is.
    /// One started here whose program ends first says so at once.
    /// It answers the address that session was present as, off the
    /// watch that proved it, whatever address the start came with:
    /// what opens the cell is said only once it can be opened, and
    /// only where it is one session's alone ([`Self::its_own`]).
    pub(super) async fn proved(&self, mut started: Started, patience: Duration) -> Reply {
        let ended = hold::outcome::path(&self.held, &started.held);
        let here = started.machine == self.machine;
        // The holder writes how its program ended as it lets it go, so
        // the file appearing is the end; looked for a few times a second,
        // as nothing else here says it.
        let ended_here = async {
            if !here {
                return std::future::pending().await;
            }
            while !tokio::fs::try_exists(&ended).await.unwrap_or(false) {
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
        };
        // A session present is looked at first, so one present as its
        // program ends is told the same way each time.
        let present = {
            let of_it = shown_by(&started);
            tokio::select! {
                biased;
                present = self.present_within(&of_it, patience) => present.ok_or(false),
                () = ended_here => Err(true),
            }
        };
        match present {
            Ok(address) => {
                started.address = self.its_own(&started, address);
                Ok(Response::Started(Box::new(self.entered(started))))
            }
            Err(ended_first) => Err(self.never_present(&started, patience, ended_first).await),
        }
    }

    /// `address`, the one the watch showed a session of `started` as,
    /// where the sessions listed show one alone in its hold, busy or
    /// idle; none where they show more. A session's hold is laid from
    /// its own presence's words, so a second presence can say it runs
    /// in a hold another's start began, and which is the start's own
    /// can't be told from what each says of itself. The person is told
    /// to open what is answered here, so it is answered only where one
    /// alone says it. One that says so alone, before the start's own is
    /// present, is answered still: nothing here tells it from the
    /// start's own.
    fn its_own(&self, started: &Started, address: String) -> Option<String> {
        let sessions = self.lock().state.sessions();
        let shown = sessions.iter().filter(|one| shown_by(started)(one)).count();
        if shown > 1 {
            said!(
                "{} on {} shows {shown} sessions, busy or idle, so the sprout that began it \
                 is answered no address: which is its own can't be told from what each says \
                 of itself",
                started.held,
                started.machine
            );
            return None;
        }
        Some(address)
    }

    /// Why no session of the start `started` was present within
    /// `patience`, and what came of it: how its program ended, where it
    /// ended here, its last words left to an attach here, which tells them
    /// to this login alone; otherwise ended as a fork's is. One whose
    /// program ended first, as `ended_first` says, is left to let go.
    async fn never_present(
        &self,
        started: &Started,
        patience: Duration,
        ended_first: bool,
    ) -> String {
        let shown = format!("it started on {} as {}", started.machine, started.held);
        if started.machine == self.machine {
            let (folder, held) = (self.held.clone(), started.held.clone());
            let kept =
                tokio::task::spawn_blocking(move || hold::outcome::read(&folder, &held)).await;
            if let Ok(Ok(Some(ended))) = kept {
                return format!(
                    "{shown}, which {} at {} before a session of it was present; `mycelium \
                     attach {}` shows its last words",
                    ended.how(),
                    ended.at,
                    started.held
                );
            }
            if ended_first {
                return format!(
                    "{shown}, whose program ended before a session of it was present, \
                     though how it ended can't be read"
                );
            }
        }
        let ended = self.ended_fork(started).await;
        let how = if started.machine == self.machine {
            String::new()
        } else {
            format!(
                "; `mycelium attach {} --on {}` joins it while it runs, or says how it ended",
                started.held, started.machine
            )
        };
        format!(
            "{shown}, but no session of it was present within {} seconds, so {ended}{how}",
            patience.as_secs()
        )
    }
}
