//! This node's answers to who asks it for a quest's record or one of
//! its documents: a client of its own socket, the end of a link among
//! them, and an asker that comes another way.

use std::sync::Arc;

use super::pieces::At;
use super::{NAMED_MOST, open};
use crate::forage;
use crate::node::{Processes, Shared, link_end, worker};
use crate::record::Session;
use crate::store::Store;
use crate::wire::{AskedBy, Chemosense, Chemosensed, Document, Hypha, HyphaPiece, OneMachine};
use crate::wire::{Reply, Response, View};

impl<S: Store> Shared<S> {
    /// The answer to a client of this node's own socket asking for the
    /// quest `quest`, and its document `name` where it names one, the
    /// log naming it as the kernel does: its process, its account and
    /// its control group, which says what it was long after the
    /// process is gone. The end of a link is such a client, and the
    /// machine and session it says asked (`asked_by`) are written
    /// beside it as its word ([`super::Documents::told_named`]), each cut to
    /// one line of [`NAMED_MOST`] letters. Said by any asker that is
    /// no link's end ([`Self::no_links_end_because`]) they are
    /// dropped, so no session is written of as a link's end is, and
    /// the log says why, once a minute as any line. They are for the
    /// log, and an ask that says them is answered from this node's
    /// own store alone, whoever says them; but that the end of a
    /// link, asking whole for a hypha the node's index holds none
    /// of, is answered what the node kept of it, read from the
    /// machine it hangs from ([`worker::kept_for_a_link`]).
    ///
    /// An ask that says none, for a hypha this node's index doesn't
    /// hold, is asked of the machines a link here reaches where a
    /// session here asks it, in a hold or proved the one that asks
    /// in none, and the node hangs from no machine
    /// ([`worker::asked_beside`]): the answer then says which
    /// machine's copy it is.
    pub(in crate::node) async fn hypha(
        &self,
        quest: String,
        name: Option<String>,
        asked_by: Option<AskedBy>,
    ) -> Reply {
        self.hypha_at(quest, name, asked_by, None).await
    }

    /// The answer to a client of this node's own socket asking for
    /// one piece of a document ([`crate::wire::Request::HyphaPiece`]):
    /// as [`Self::hypha`] answers and logs an ask for the document, its
    /// document the piece that begins where the ask says, or whole
    /// where it is short enough by now and its first piece is asked.
    pub(in crate::node) async fn hypha_piece(&self, asked: HyphaPiece) -> Reply {
        let HyphaPiece {
            quest,
            document,
            begins,
            hash,
            asked_by,
        } = asked;
        let at = At { begins, hash };
        self.hypha_at(quest, Some(document), asked_by, Some(at))
            .await
    }

    /// The answer to a client of this node's own socket asking which
    /// of this machine's quests say `asked`'s words
    /// ([`crate::wire::Request::Chemosense`]): this node's own records
    /// under its own name, once the ask is seen to keep its bounds.
    /// The log names the asker as the kernel does, as it does of a
    /// quest asked for.
    ///
    /// Where this node hangs from no machine and the asker is a
    /// session in a hold it keeps, or the one session it proves
    /// asks in none ([`worker::own_asker`]), each
    /// machine its links reach is asked the same words at the same
    /// time, and stands after this one in the answer
    /// ([`worker::beside_own`]): a record a worker alone keeps is no
    /// file here. Such an asker is answered as many a minute as a
    /// hold is on the worker socket, a hold's counted with what it
    /// asks there, since each ask costs every machine reached a
    /// reading.
    /// Any other asker is answered of this machine alone, the end of
    /// a link among them, and counted as nothing. The end of a link
    /// is answered of what this node kept too, of the hyphae it read
    /// from the machine it hangs from, as one answer with its own
    /// ([`worker::sensed_with_kept`]).
    pub(in crate::node) async fn chemosense(&self, asked: Chemosense) -> Reply {
        asked.bounded()?;
        let session = worker::own_asker(self, &asked).await?;
        let procs = match self.processes.kernel() {
            Processes::Folder(procs) => Some(procs.as_path()),
            _ => None,
        };
        let client = (self.client, self.client_user);
        let by = crate::take::told::Asker::of(client, procs, None).to_string();
        let own = Arc::clone(&self.documents).chemosensed(by.clone(), asked.clone());
        let kept = asked.clone();
        let far = async {
            match &session {
                Some(session) => worker::beside_own(self, session, asked).await,
                None => Vec::new(),
            }
        };
        let (own, far) = tokio::join!(own, far);
        let mut own = own?;
        if session.is_none() && self.no_links_end_because().await.is_none() {
            own = worker::sensed_with_kept(self, by, kept, own).await;
        }
        let mut machines = vec![OneMachine::said(self.machine.clone(), own)];
        machines.extend(far);
        Ok(Response::Chemosense(Chemosensed { machines }))
    }

    /// [`Self::hypha`], and with `at` the piece of the document that
    /// begins there: a view's word names no document a piece is of,
    /// so one asked a piece of is held to a document's rules.
    async fn hypha_at(
        &self,
        quest: String,
        name: Option<String>,
        asked_by: Option<AskedBy>,
        at: Option<At>,
    ) -> Reply {
        let procs = match self.processes.kernel() {
            Processes::Folder(procs) => Some(procs.as_path()),
            _ => None,
        };
        let client = (self.client, self.client_user);
        let asker = crate::take::told::Asker::of(client, procs, None).to_string();
        let cut =
            |said: &str| -> String { (forage::one_line(said).chars().take(NAMED_MOST)).collect() };
        // Only an ask whole and of this socket's own asker is one
        // other machines are asked for.
        let its_own = asked_by.is_none() && at.is_none();
        let unbelieved = match &asked_by {
            Some(_) => self.no_links_end_because().await,
            None => None,
        };
        if let Some(why) = &unbelieved {
            let left = "names who asked, which this log leaves out";
            (self.documents).told(format!("mycelium: {asker} {left}: {why}"));
        }
        let named = asked_by
            .filter(|_| unbelieved.is_none())
            .map(|AskedBy { machine, by }| AskedBy {
                machine: cut(&machine),
                by: cut(&by),
            });
        // A cell's view is of no quest, and the store isn't read for
        // it.
        let viewed = name.as_deref().and_then(View::named);
        if let (Some(view @ (View::Cell | View::Cells)), None) = (viewed, &at) {
            let who = (asker.as_str(), named.as_ref());
            return self.cells_asked(who, view, &quest).await;
        }
        if its_own && viewed.is_none() {
            let beside = worker::asked_beside(self, &quest, name.as_deref()).await;
            if let Some(answered) = beside {
                return answered;
            }
        }
        let holding = quest.clone();
        // The end of a link asking whole, and who it says asked, as
        // the log of what this node kept names them.
        let links = named.as_ref().filter(|_| at.is_none() && viewed.is_none());
        let links = links.map(|AskedBy { machine, by }| {
            format!("{asker}, for {by:?} of {machine:?} by its link's end's word")
        });
        let document = name.clone();
        let own = Arc::clone(&self.documents).asked_for_one((asker, named), quest, name, at);
        let own = match (own.await, links) {
            (Err(why), Some(by)) => {
                let document = document.as_deref();
                let kept = worker::kept_for_a_link(self, &by, &holding, document).await;
                kept.ok_or(why)
            }
            (own, _) => own,
        };
        own.map(|hypha| Response::Hypha(Box::new(self.held_by(&holding, hypha))))
    }

    /// `hypha`, this node's answer for the quest `quest`, with the
    /// sessions this node knows work on that quest named in its open
    /// view, where it holds one ([`open::holders`]): never of a quest
    /// that keeps its documents home, since a session's own row says
    /// its quest's title, so naming who works on one would name it.
    /// A session names its quest by its whole id, which the answer's
    /// record says where the quest was asked for by its tag.
    fn held_by(&self, quest: &str, mut hypha: Hypha) -> Hypha {
        let held = crate::link::hyphae::tagged::id_answered(quest, &hypha.record);
        let quest = held.map(str::to_owned);
        if let (Some(Document::Open(view)), Some(quest)) = (&mut hypha.document, quest)
            && !view.home
        {
            let works_on = |session: &&Session| session.quest.as_deref() == Some(quest.as_str());
            let inner = self.lock();
            let sessions: Vec<&Session> = inner.state.each_session().filter(works_on).collect();
            (view.holders, view.more) = open::holders(&sessions, view.more);
        }
        hypha
    }

    /// Why who asks is no end of a link, whose word of who asked the
    /// log writes, in words its line can say, or nothing where it is
    /// one. A link's end is a process of this node's own account that
    /// is this node's own process, as the end of a link it dialled is;
    /// or, where no person works and sessions run as an account of
    /// their own, one that speaks for a link
    /// ([`link_end::no_links_end_because`]), as the end of a link
    /// another machine dialled does on an agents' machine. A session is
    /// neither, so what it says of who asked is never written. It errs
    /// towards no: where a person works a session runs as this node's
    /// account and may shed every mark of what it is, so the end SSH
    /// started there is believed no more than it, nor is any asker but this
    /// node's own process on a machine whose kernel proves no link's end,
    /// as a Mac. Only an asker on such a machine is judged, so an ask
    /// elsewhere waits on nothing for it.
    async fn no_links_end_because(&self) -> Option<String> {
        if self.client_user != Some(rustix::process::geteuid().as_raw()) {
            return Some("it is no process of this node's account".to_owned());
        }
        let own = std::process::id();
        if (self.client).is_some_and(|pid| u32::try_from(pid) == Ok(own)) {
            return None;
        }
        if !self.processes.is_unattended() {
            let why = "a person works here, where only this node's own process is believed";
            return Some(why.to_owned());
        }
        if !self.starts_apart {
            let why = "sessions here run as this node's account, so any could say it";
            return Some(why.to_owned());
        }
        let Ok((_, claims)) = self.judged().await else {
            return Some("it couldn't be judged".to_owned());
        };
        let (client, began) = (self.client, self.client_started);
        link_end::no_links_end_because(client, began, &claims, &self.processes)
    }

    /// The document `name` of the quest `quest`, as `asker` asked this
    /// node for it by a way other than its own socket: every term a
    /// document is sent on is held in [`super::Documents::asked`], behind
    /// this and [`Self::hypha`] alike.
    ///
    /// # Errors
    ///
    /// As [`super::Documents::asked`].
    pub(in crate::node) async fn document(
        &self,
        asker: String,
        quest: String,
        name: String,
    ) -> Result<Hypha, String> {
        let holding = quest.clone();
        Arc::clone(&self.documents)
            .asked(asker, quest, Some(name))
            .await
            .map(|hypha| self.held_by(&holding, hypha))
    }
}
