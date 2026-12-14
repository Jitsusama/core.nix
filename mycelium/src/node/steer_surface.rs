//! Which of the person's surfaces asks a steer, as the node proves
//! it: by the reading that proves a sprout's
//! ([`super::asker::surface`]), of the process at the steer's
//! connection, its log saying the one line of it. A steer that says
//! no surface costs no reading and says no line.

use super::{Shared, asker::surface};
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// The surface that asks a steer whose asker `said` one, where
    /// the node proves it of that asker; none where it said none, or
    /// where the word is dropped, which the log says with why.
    ///
    /// # Errors
    ///
    /// When who asks couldn't be told at all, as a sprout is refused
    /// then.
    pub(super) async fn surface_asking(
        &self,
        said: Option<&str>,
    ) -> Result<Option<String>, String> {
        let Some(said) = said else {
            return Ok(None);
        };
        let (by, _) = self.judged().await?;
        let said = Some(said.to_owned());
        let peer = (self.client, self.client_started);
        let (declared_at, processes) = (self.declared.clone(), self.processes.clone());
        // What's declared is read off the node's serving thread, so a
        // folder that hangs holds up only this steer.
        let read = tokio::task::spawn_blocking(move || {
            let known = crate::declared::known(&declared_at);
            surface::read(said, by, peer, &processes, &known)
        })
        .await
        .map_err(|error| format!("what proves a surface couldn't be read: {error}"))?;
        // Said whether the steer is then told or not: what is proved
        // is its asker, and a word dropped is dropped either way.
        if let Some(read) = &read {
            said!("{}", read.line("steer"));
        }
        Ok(read.and_then(surface::Read::proved))
    }
}
