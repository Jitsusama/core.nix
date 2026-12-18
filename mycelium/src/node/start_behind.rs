//! A plain start at the node's own socket that says the person is
//! behind its asker: the word a cell's session says of itself as it
//! starts another, so the session it starts may be let do what the
//! person asked of the first. The node takes the word off the start
//! and reads how the asking hold stood, as it does of a sprout there
//! ([`asking_hold::of_client`]), and the start goes on as any start
//! does, saying who asked it with that reading where one is kept.

use std::sync::Arc;

use super::{Shared, asking_hold};
use crate::store::Store;
use crate::wire::{By, Reply, Start};

impl<S: Store> Shared<S> {
    /// Starts `asked` as [`Self::start`] does, once what it says of
    /// who is behind its asker is taken off it. A start that says
    /// nothing of it is started as it ever was, with no hold read.
    /// One that says it has its asker's hold read first, off the
    /// thread that serves the ask, since a record or a process is
    /// read from the disk; what that reading drops is said in the
    /// node's log and stops no start.
    pub(super) async fn start_said_behind(&self, mut asked: Start) -> Reply {
        // A new pi told to load a hypha a session here extends
        // would be that hypha's second session. The person's own
        // start is left to start: the refusal's way is a sprout,
        // which is no way for a hand at a launcher.
        if let Some(why) = self.loads_extended(&asked)
            && !matches!(self.judged().await, Ok((By::Person, _)))
        {
            return Err(why);
        }
        if std::mem::take(&mut asked.behind).nobody() {
            return self.start(asked).await;
        }
        let says = asking_hold::Words {
            typed: None,
            behind: true,
            models: crate::wire::PersonsModel::default(),
            ask: asking_hold::Ask::Start,
        };
        let asking = self.client.map(|client| (client, self.client_started));
        let (held, processes) = (self.held.clone(), self.processes.clone());
        let among = self.asked_among();
        let read = tokio::task::spawn_blocking(move || {
            asking_hold::of_client(&held, asking, (&processes, &among), says)
        });
        let (stood, dropped) = read.await.unwrap_or_else(|error| {
            let unread = format!(
                "a start at the node's own socket said that the person is behind it, and \
                 none of it is kept: how its asker's hold stood couldn't be read: {error}; \
                 it goes on as one that said nothing of who is behind it"
            );
            (None, Some(unread))
        });
        if let Some(dropped) = dropped {
            said!("{dropped}");
        }
        // Asked as this client, saying how its hold stood.
        let mut asking = self.clone();
        let read = asking_hold::Asking {
            stood,
            surface: None,
            session: None,
            no_machine: false.into(),
            fed: None,
        };
        asking.sprout_asking = Some(Arc::new(read));
        asking.start(asked).await
    }
}
