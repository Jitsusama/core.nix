//! Which of the person's surfaces asks a steer, as the node proves
//! it: by the reading that proves a sprout's
//! ([`super::asker::surface`]), of the process at the steer's
//! connection, its log saying the one line of it. A steer that says
//! no surface costs no reading and says no line. Nothing here
//! refuses a steer: a word the node can't prove is dropped, one
//! whose asker it couldn't read at all among them.

use super::{Shared, asker::surface};
use crate::store::Store;
use crate::wire::By;

impl<S: Store> Shared<S> {
    /// The surface that asks a steer whose asker `said` one, where
    /// the node proves it of that asker; none where it said none, or
    /// where the word is dropped, which the log says with why. An
    /// asker that couldn't be read at all has its word dropped as
    /// any the node can't prove: the steer goes through without the
    /// word either way, so refusing it would guard nothing.
    pub(super) async fn surface_asking(&self, said: Option<&str>) -> Option<String> {
        let said = said?.to_owned();
        let read = match self.judged().await {
            Ok((by, _)) => self.surface_read(said, by).await,
            Err(why) => Some(surface::Read::unread(said, why)),
        }?;
        // Said whether the steer is then told or not: what is proved
        // is its asker, and a word dropped is dropped either way.
        said!("{}", read.line("steer"));
        read.proved()
    }

    /// What the node reads of the surface `said` by an asker judged
    /// `by`. What's declared is read off the node's serving thread,
    /// so a folder that hangs holds up only this steer.
    async fn surface_read(&self, said: String, by: By) -> Option<surface::Read> {
        let (word, peer) = (said.clone(), (self.client, self.client_started));
        let (declared_at, processes) = (self.declared.clone(), self.processes.clone());
        let read = tokio::task::spawn_blocking(move || {
            let known = crate::declared::known(&declared_at);
            surface::read(Some(word), by, peer, &processes, &known)
        })
        .await;
        read.unwrap_or_else(|error| {
            let why = format!("what proves a surface couldn't be read: {error}");
            Some(surface::Read::unread(said, why))
        })
    }
}
