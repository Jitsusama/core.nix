//! An act that hands its asker a file ([`crate::acts::handed`]),
//! as the node that runs it takes it: where the file goes is settled
//! before the act runs, and the file is sent once it has.
//!
//! Where it goes is the node's word and nobody else's. The machine
//! is the one whose own link brought the ask, as that link proved
//! it, and the hypha is the one this node holds of the asking
//! session on that machine: what that session's own node says of
//! it, a filter and no proof, as for the hyphae an act runs for
//! ([`crate::acts::hyphae`]). Nothing the asker says and nothing the
//! act's program says names either, so an act's asker is sent that
//! run's own file and nothing else of this machine's. An ask handed
//! on by another node came from that node, whatever it says of where
//! it was asked, so its file would go no further than there: it is
//! refused, as is one asked on this machine itself.
//!
//! What this node knows before the act runs refuses it then, so no
//! program runs whose file could reach nobody: an asker of no
//! hypha, no way to its machine that carries a bulk stream, a
//! machine that doesn't declare it lands one, as many sends in hand
//! as may be. Once the program has ended well, the file its last
//! line names is looked at and taken as a send
//! ([`crate::bulk::sends::Sends::hand`]), and only then is the act
//! said to have ended well: one whose file can't be sent ends as an
//! act that didn't start does, in the words that say why. The send
//! goes on by itself after that, among the node's sends in hand,
//! and the run's folder goes when it is over. What the landing end
//! refuses once the stream runs is kept with the send and said to
//! nobody here.

use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::mpsc;

use super::super::bulk_sent::Dialling;
use super::super::{Shared, refused};
use crate::acts::handed::{HANDS, Last, Left, Named};
use crate::acts::unhanded;
use crate::bulk::dialled::Stream;
use crate::bulk::lines::is_name;
use crate::bulk::sending::Sending;
use crate::bulk::sends::{IN_HAND_MOST, Sends};
use crate::bulk::unsent;
use crate::carry::through::short_host;
use crate::declared::takes_bulk;
use crate::run;
use crate::store::Store;
use crate::wire::Ran;

/// The file an act is to hand, settled before it runs: where it
/// goes, and the folder its run leaves it in.
pub(in crate::node) struct Handing {
    /// The act, by its name.
    act: String,
    /// This machine.
    here: String,
    /// The machine the file goes to.
    to: String,
    /// The hypha whose scratch it goes into there, by its id.
    quest: String,
    left: Left,
    /// Where this machine's holds lie.
    held: PathBuf,
    sends: Arc<Sends>,
    dials: Dialling,
}

impl<S: Store> Shared<S> {
    /// Settles where the file of the act `name`, whose row says it
    /// hands one, goes: to `from`, the machine whose link brought
    /// the ask, into the scratch of the hypha this node holds of the
    /// session at `cell` there; `started` is this node's record of
    /// the ask.
    ///
    /// # Errors
    ///
    /// Where the file could reach nobody, in the words that say why
    /// ([`unhanded`]): the ask was made here, or handed on by
    /// another node; this node holds no hypha of its asker; it
    /// keeps no way to `from` that carries a bulk stream; `from`
    /// doesn't declare that it lands one; as many sends are in hand
    /// as may be; or the run's folder can't be made.
    pub(in crate::node) fn hands(
        &self,
        name: &str,
        (from, cell): (Option<&str>, Option<&str>),
        started: &serde_json::Value,
    ) -> Result<Handing, String> {
        let here = self.machine.as_str();
        let Some(to) = from else {
            return Err(unhanded::asked_here(here, name));
        };
        if started.get("asked_on").is_some() {
            return Err(unhanded::handed_on(here, name, to));
        }
        let theirs = cell.and_then(|address| {
            let node = self.lock();
            let mut held = node.state.each_session();
            held.find(|one| one.address == address && one.machine == to)
                .and_then(|one| one.quest.clone())
        });
        let Some(quest) = theirs.filter(|quest| is_name(quest)) else {
            return Err(unhanded::no_hypha(here, name, to));
        };
        if !self.carries_bulk_to(to) {
            return Err(unhanded::no_stream(here, name, to));
        }
        let there = self.others().into_iter().find(|one| one.name == to);
        if !takes_bulk(there.as_ref().and_then(|one| one.declared.as_ref())) {
            return Err(unhanded::lands_none(here, name, to));
        }
        if self.run.sends.in_hand() >= IN_HAND_MOST {
            return Err(unsent::in_hand_most(short_host(here)));
        }
        let state = self.keeps()?.state;
        let left = Left::under(&state)
            .map_err(|error| unhanded::no_folder(here, name, &error.to_string()))?;
        Ok(Handing {
            act: name.to_owned(),
            here: here.to_owned(),
            to: to.to_owned(),
            quest,
            left,
            held: self.held.clone(),
            sends: Arc::clone(&self.run.sends),
            dials: Dialling {
                ways: Arc::clone(&self.run.ways),
                bringing: self.bringing.clone(),
                realm: self.realm.clone(),
                to: to.to_owned(),
                through: Stream::dialled,
            },
        })
    }
}

impl Handing {
    /// Runs `words`, the act's, with its folder named to them
    /// ([`HANDS`]) and fed `pieces` where its ask came with input,
    /// handing what they say to `ran` as they say it.
    /// Where they end well the file their last line names is taken
    /// as a send before `ran` is told so; where it can't be, `ran`
    /// is told why in place of how they ended. However it ends
    /// short of a send taken, the folder goes with this.
    pub(in crate::node) async fn ran(
        self,
        words: Vec<String>,
        pieces: Option<run::fed::Pieces>,
        ran: mpsc::Sender<Ran>,
    ) {
        let (within, mut said) = mpsc::channel(run::BACKLOG);
        let given = (HANDS, self.left.path().to_owned());
        tokio::spawn(run::fed::declared(words, Some(given), pieces, within));
        let mut last = Last::default();
        let ended = loop {
            let next = tokio::select! {
                next = said.recv() => next,
                // Dropping what it says stops the words.
                () = ran.closed() => return,
            };
            match next {
                Some(Ran::Exited(0)) => match self.handed(&last.line()).await {
                    Ok(()) => break Ran::Exited(0),
                    Err(why) => {
                        refused(&why);
                        break Ran::Failed(why);
                    }
                },
                Some(ended) if ended.ends() => {
                    // The folder goes before its asker hears.
                    drop(self);
                    break ended;
                }
                Some(next) => {
                    if let Ran::Out(piece) = &next {
                        last.heard(&run::bytes(piece).unwrap_or_default());
                    }
                    if ran.send(next).await.is_err() {
                        return;
                    }
                }
                None => return,
            }
        };
        // A reader that let go meanwhile hears nothing.
        let _ = ran.send(ended).await;
    }

    /// Takes the file `line`, the run's last, names as a send to
    /// the machine and the hypha settled, the run's folder kept
    /// until that send is over.
    async fn handed(self, line: &[u8]) -> Result<(), String> {
        let Self {
            act,
            here,
            to,
            quest,
            left,
            held,
            sends,
            dials,
        } = self;
        let unnamed = || unhanded::unnamed(&here, &act);
        let named = Named::read(line).ok_or_else(unnamed)?;
        let folder = left.path().to_owned();
        // Hashed off the node's own threads: a file of any size.
        let lies = {
            let (named, folder) = (named.clone(), folder.clone());
            tokio::task::spawn_blocking(move || named.lies(&folder))
        };
        let lies = lies.await.unwrap_or_else(|error| Err(error.to_string()));
        lies.map_err(|why| unhanded::unlike(&here, &act, &named.file, &why))?;
        let file = (named.file.as_str(), named.bytes, named.sha256.as_str());
        let sending = Sending::handed((&here, &to), &quest, file, folder).ok_or_else(unnamed)?;
        sends.hand(sending, held, left, dials).await?;
        said!(
            "act {act} handed {} of {} bytes, which goes to {to} for {quest} by the bulk road",
            named.file,
            named.bytes
        );
        Ok(())
    }
}
