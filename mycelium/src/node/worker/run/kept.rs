//! An act a session asks kept on the worker socket, and an ask of
//! what this machine keeps. A session on a worker machine keeps
//! nothing past itself: it lays no run on its own machine and
//! reaches no service manager in its fence. So its node keeps the
//! act for it ([`acted::kept`]): who asks is proved here as for any
//! run of this socket, while the session is there to prove, and the
//! node asks from then on, vouching for that session by what it
//! kept ([`super::asked_again`]).
//!
//! The ask waits on no link and names no road: whether the machine
//! it names is reached, and how, is read at each asking, so one
//! kept while no link reaches the machine that made this one is
//! asked as that link comes.
//!
//! What is kept is read by its name, as a laid run's is. Its name
//! says this machine, which a run of this socket never names, so an
//! ask of a run laid before that names this machine is answered
//! here, of what this node keeps, for the session the node proved.

use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::super::super::acted::kept::Below;
use super::super::super::{Shared, hand_on_run, run_asked, write};
use super::super::Reply;
use super::{Running, a_run, an_act, named_as_one_may, proved, vouching};
use crate::declared::Kind;
use crate::store::Store;
use crate::wire::{By, Run};

/// Why an ask that says it is kept and names no act is asked
/// nothing: the word is never dropped.
const ONLY_AN_ACTS: &str = "only an act is asked kept, and this ask names a command, so \
                            nothing is asked: ask a run by its command alone";

/// Whether `asked` is this node's own to answer, with no machine
/// asked first: an act asked kept, or an ask of a run laid before
/// that names this machine, which holds what it keeps.
pub(super) fn is_asked<S: Store>(shared: &Shared<S>, asked: &Running) -> bool {
    asked.kept || (asked.ran.is_some() && asked.on == shared.machine)
}

/// Answers a connection whose first ask is `asked`, an act asked
/// kept or an ask of what this machine keeps ([`is_asked`]), for
/// the process `client`: why it isn't taken, in one line; or, as a
/// run's answer, this machine and then the one line an act kept is
/// answered or what an ask of one kept is.
pub(super) async fn asked<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    mut asked: Running,
    lines: Lines<BufReader<OwnedReadHalf>>,
    mut writing: OwnedWriteHalf,
) {
    let proved = if asked.kept && asked.act.is_none() {
        Err(ONLY_AN_ACTS.to_owned())
    } else {
        named_as_one_may(&mut asked).and_then(|_| proved(shared, client))
    };
    let (hold, session, hypha) = match proved {
        Ok(proved) => proved,
        Err(why) => {
            // An asker that hung up already hears nothing either way.
            let _ = write(&mut writing, &Reply::Err(why)).await;
            return;
        }
    };
    let Running {
        on,
        act,
        with,
        fed,
        ran,
        ..
    } = asked;
    let Some(name) = act else {
        let Some(of) = ran else { return };
        said!(
            "{} in {hold} asks of what {} keeps as {}",
            session.address,
            shared.machine,
            of.name.escape_debug()
        );
        let node = vouching(shared, By::Agent(Kind::Fence), Some(session.id));
        let run = Run {
            quest: Some(hypha),
            ..a_run((on, (None, Vec::new())), None, Vec::new(), (None, Some(of)))
        };
        return hand_on_run(&node, run, lines, writing).await;
    };
    said!(
        "{} in {hold} asks the act {name} on {on}, kept, for {hypha}",
        session.address
    );
    let run = an_act((name, with, fed), on, session.address.clone(), None);
    let below = Below {
        hold,
        session: session.id,
        address: session.address,
        hypha,
    };
    let mut stops = shared.hears_stop(&run);
    if run.fed.is_some() {
        let keeps = |run: Run, input| async move {
            shared.keeps_act(run, Some(input), Some(below)).await
        };
        return run_asked::fed_by(run, lines.into_inner(), writing, stops, keeps).await;
    }
    let keeping = Box::pin(shared.keeps_act(run, None, Some(below)));
    let kept = stops.unless_stopped(keeping).await;
    run_asked::told(kept, lines, writing, stops).await;
}
