//! A builder a worker's session borrows of the machine that made it,
//! asked on the worker socket, since a worker's session has no node socket
//! to ask a start through. The node relays exactly the start that
//! machine's gate admits, `nix-offload lend QUEST ID`, over the link that
//! machine dialled, and answers as it does.
//!
//! The machine asked is the one the node's own command line names it
//! borrows from (`--lends-from`), never one the ask names. Which session
//! asks is the kernel's word, as for a sprout: the one the node lists in
//! the hold the asking process runs in. Its quest is that session's own
//! word, as its presence says, so a session may borrow for any quest it
//! says it works on. The maker judges again whether it lends this worker
//! a builder for that quest at all, from what it gave the worker, so this
//! side refuses early and grants nothing.

use serde::Deserialize;
use tokio::net::unix::OwnedWriteHalf;

use super::super::{Shared, write};
use super::asks::Said;
use super::{own, sprout};
use crate::link::starts::Unsent;
use crate::placement::{Need, Work};
use crate::store::Store;
use crate::wire::{Response, Start, Started};

/// The program and act the maker's gate admits from a worker.
const LEND: [&str; 2] = ["nix-offload", "lend"];

/// A lend as the worker socket takes it: the quest and the lend's id,
/// nothing else. Any other field refuses the ask, so nothing a session
/// adds can name a machine, a program or a folder.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Lending {
    /// The quest whose scratch holds the lend's request.
    quest: String,
    /// The lend's id, forty lowercase hex digits, naming its folder.
    id: String,
}

/// Answers on `writing` a connection whose first ask is the lend
/// `asked`, for the process `client` ([`lend`]).
pub(super) async fn answer<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: &Lending,
    mut writing: OwnedWriteHalf,
) {
    let reply = lend(shared, client, asked).await.map(Said::Started);
    // A session that hung up already hears nothing either way.
    let _ = write(&mut writing, &reply).await;
}

/// Asks the machine this one borrows from to lend a builder for `asked`,
/// for the session in the hold the process `client` runs in, while it
/// is still the one that connected ([`own::asker_hold`]), answering as
/// that machine started it; or why not, in one line, the maker's
/// refusal in its own words.
pub(super) async fn lend<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: &Lending,
) -> Result<Started, String> {
    let lender = shared.lends_from.clone().ok_or_else(|| {
        "this machine borrows from no machine: its node names none with --lends-from, so no \
         builder is lent here"
            .to_owned()
    })?;
    let command: Vec<String> = LEND
        .into_iter()
        .chain([asked.quest.as_str(), asked.id.as_str()])
        .map(str::to_owned)
        .collect();
    crate::gate::asked(&command).map_err(|why| format!("no lend is asked: {why}"))?;
    let hold = own::asker_hold(&shared.held, client, &shared.processes)?;
    let session = sprout::asking_in(shared, &hold)?;
    if session.quest.as_deref() != Some(asked.quest.as_str()) {
        return Err(format!(
            "{} in {hold} works on {}, so it borrows nothing for {}: a builder is lent only for \
             the hypha its session is present on, and no call here lends one for another: tell \
             your orchestrator, as a finding",
            session.address,
            session.quest.as_deref().unwrap_or("no hypha"),
            asked.quest
        ));
    }
    // Who asked, for which quest and lend, and of whom.
    said!(
        "{} in {hold} borrows a builder of {lender} for {}, lend {}",
        session.address,
        asked.quest,
        asked.id
    );
    let start = Start {
        work: Work {
            needs: vec![Need::Machine(lender.to_string())],
            prefers: Vec::new(),
            tolerates: Vec::new(),
            may_wait: false,
            lasts: None,
            fence: None,
        },
        folder: None,
        strict: true,
        command,
        may_cost: false,
        carries: false,
        none_joined: false.into(),
        once: None,
        title: None,
        owner: None,
        zone: None,
        made_by: None,
        asked: None,
        starter: None,
        arrival_kept: false.into(),
        // A borrowed builder is no session and asks nobody, so it
        // says nothing, whoever attends the session that borrows.
        unattended: crate::wire::Unattended::Unsaid,
        behind: false.into(),
    };
    let (answered, handed) = match shared.asks.ask(&lender, start).await {
        Ok(Ok(Response::Started(started))) => (Ok(*started), false),
        Ok(Ok(_)) => (
            Err(format!("{lender} answered the lend with no start")),
            false,
        ),
        Ok(Err(why)) => (Err(why), false),
        // Handed to the link, the lend may have gone on to the lender and
        // be under way there, its result still coming back to the lend's
        // folder, so it isn't told as a lend that never started.
        Err(Unsent { why, sent: true }) => (
            Err(format!(
                "{why}; it was handed to the link to {lender}, so it may have started there and \
                 its result come back"
            )),
            true,
        ),
        Err(unsent) => (Err(unsent.why), false),
    };
    match &answered {
        Ok(started) => said!(
            "{} in {hold} borrows through {lender}'s {}",
            session.address,
            started.held
        ),
        Err(why) if handed => said!(
            "{} in {hold} may be borrowing of {lender}: {why}",
            session.address
        ),
        Err(why) => said!("{} in {hold} borrowed nothing: {why}", session.address),
    }
    answered
}
