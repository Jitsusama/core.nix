//! Which frame waits its turn and which is heard ahead: what an
//! asker waits for, what a share or facts are, what goes ahead of
//! them or of a run kept behind them, and what asks something of
//! the end that hears it.

use crate::lend::Lent;
use crate::link::frames::kinds::Frame;
use crate::wire::Ran;

/// Whether `frame` is an ask, the head or the end of the answer to
/// one, or what stops a run or a lend asked: someone waits for what
/// comes of it, most with a time to give up at, and there are only
/// as many as were asked. A piece of what a run writes or of a lent
/// answer's body is none, nor is the word that one more may be sent
/// (`Taken`): they come as many as a command prints or a model
/// says, so on a link a lent model call streams over one is in view
/// nearly always, and nobody gives up on a piece. A `Taken` is what
/// lets the far end send its next piece, the end among them, so a
/// stream moves no faster than its `Taken`s are heard: unheld, each
/// still waits out a share for every sixteen heard ahead (round
/// council-20261207T100645905-000075, F8, F14). The rest an end
/// says by itself, of its sessions and their words and of what it
/// holds, as often as those move. Every frame is named, and each
/// kind of what a run or a lend brings, so one added later is
/// weighed here.
pub(super) fn awaited(frame: &Frame) -> bool {
    match frame {
        Frame::Ran { ran, .. } => match ran {
            Ran::Exited(_) | Ran::Failed(_) => true,
            Ran::Out(_) | Ran::Err(_) => false,
        },
        Frame::Lent { lent, .. } => match lent {
            Lent::Head { .. } | Lent::Done | Lent::Refused { .. } => true,
            Lent::Body(_) => false,
        },
        Frame::Entered { entered, .. } => entered.ends(),
        Frame::Started { .. }
        | Frame::Steer { .. }
        | Frame::Update { .. }
        | Frame::Stood { .. }
        | Frame::Stays { .. }
        | Frame::Stops { .. }
        | Frame::StartsOf { .. }
        | Frame::Unbegun { .. }
        | Frame::Regrow { .. }
        | Frame::Weigh { .. }
        | Frame::Stands { .. }
        | Frame::Uses { .. }
        | Frame::Sessions { .. }
        | Frame::Secret { .. }
        | Frame::Take { .. }
        | Frame::End { .. }
        | Frame::Unrun { .. }
        | Frame::Lend { .. }
        | Frame::Unlend { .. }
        | Frame::Settle { .. }
        | Frame::LayAhead(_)
        | Frame::SettleLanded(_)
        | Frame::Moves { .. }
        | Frame::Lands(_)
        | Frame::Hypha { .. }
        | Frame::Chemosense { .. }
        | Frame::Senses(_)
        | Frame::JoinBack(_)
        | Frame::Entries { .. }
        | Frame::Unentries { .. }
        | Frame::Start { .. }
        | Frame::Carry { .. }
        | Frame::Run { .. } => true,
        Frame::Taken { .. }
        | Frame::Feed { .. }
        | Frame::FeedTaken { .. }
        | Frame::Message { .. }
        | Frame::Presence { .. }
        | Frame::Patch { .. }
        | Frame::Ended { .. }
        | Frame::Away { .. }
        | Frame::Back { .. }
        | Frame::Bidding { .. }
        | Frame::Replies(_)
        | Frame::Hands(_)
        | Frame::Arrangement { .. }
        | Frame::EndedHere { .. }
        | Frame::Ways { .. }
        | Frame::Watched { .. }
        | Frame::Got { .. }
        | Frame::Follow { .. }
        | Frame::Carries { .. }
        | Frame::SwearBy { .. }
        | Frame::Sworn { .. }
        | Frame::Hello(_)
        | Frame::Have { .. }
        | Frame::Share(_)
        | Frame::Machine(_)
        | Frame::HandedOver => false,
    }
}

/// Whether `frame` is a share, which a frame heard ahead passes.
pub(super) const fn shares(frame: &Frame) -> bool {
    matches!(frame, Frame::Share(_))
}

/// Whether `frame` is a share or facts, which a frame heard ahead
/// passes once the other end has said its machine.
pub(super) const fn shares_and_facts(frame: &Frame) -> bool {
    matches!(frame, Frame::Share(_) | Frame::Machine(_))
}

/// Whether `frame`, the first waiting that is neither a share nor
/// facts, is heard ahead of the shares and facts before it: whatever
/// reads nothing a share brings. Every frame is named, so one added
/// later is weighed here.
///
/// What the other end says of its sessions and its answers go ahead
/// ([`jumps_shares`]), and so does what it asks, but for a start, a
/// carry and a run. Until 5 December 2026 every ask kept its place, so
/// a steer the person typed to a session on a machine taking a quest's
/// scratch waited behind every share said before it. A steer, an end,
/// an update or a take, a lend and what a machine hands another, and
/// what stops a run or a lend find nothing in a share, nor do the
/// talks the other end follows and the carries it tells of. A quest
/// asked is judged by this machine's own marks and the READMEs here,
/// and the one mark a share of the other end's writes, that it began a
/// quest, only adds to what it reaches: heard ahead of that share, the
/// ask is refused and asked again, never answered more.
///
/// A start keeps its place, since a carried session's start must find
/// the shares said before it written, and a carry, which hands a quest
/// on as this end then holds it. A run does too, whether it names a
/// quest or not: the node judges it by the ledger of its quest and of
/// each quest whose sessions hold the tree it runs in, and a share of
/// any kind may write those, the word of what the other end holds, its
/// ask for a file, and the first file written of a record kept aside.
/// The end that sends lets a run pass a file ([`outbox`]), since
/// holding it there would send the file's bytes ahead of their pace;
/// waiting for a share already here costs none. So does a handover,
/// said once its shares are, the word of what the other end has, a
/// second hello, and a frame that couldn't be read, so a link ends
/// where it broke.
///
/// What keeps its place holds what was said after it, so a steer said
/// after a start still waits for the shares before that one, and what
/// stops a run for the run. A run alone is passed, by what
/// [`passes_a_run`].
///
/// [`outbox`]: crate::link::outbox
pub(in crate::link) const fn heard_ahead(frame: &Frame) -> bool {
    match frame {
        Frame::Message { .. }
        | Frame::Presence { .. }
        | Frame::Patch { .. }
        | Frame::Ended { .. }
        | Frame::Away { .. }
        | Frame::Back { .. }
        | Frame::Bidding { .. }
        | Frame::Replies(_)
        | Frame::Ran { .. }
        | Frame::Arrangement { .. }
        | Frame::EndedHere { .. }
        | Frame::Taken { .. }
        | Frame::Feed { .. }
        | Frame::FeedTaken { .. }
        | Frame::Lent { .. }
        | Frame::Started { .. }
        | Frame::Steer { .. }
        | Frame::Update { .. }
        | Frame::Stood { .. }
        | Frame::Stays { .. }
        | Frame::Stops { .. }
        | Frame::StartsOf { .. }
        | Frame::Unbegun { .. }
        | Frame::Regrow { .. }
        | Frame::Weigh { .. }
        | Frame::Stands { .. }
        | Frame::Uses { .. }
        | Frame::Sessions { .. }
        | Frame::Secret { .. }
        | Frame::Take { .. }
        | Frame::End { .. }
        | Frame::Unrun { .. }
        | Frame::Lend { .. }
        | Frame::Unlend { .. }
        | Frame::Settle { .. }
        | Frame::LayAhead(_)
        | Frame::SettleLanded(_)
        | Frame::Moves { .. }
        | Frame::Lands(_)
        | Frame::Hypha { .. }
        | Frame::JoinBack(_)
        | Frame::Senses(_)
        | Frame::Chemosense { .. }
        | Frame::Entries { .. }
        | Frame::Entered { .. }
        | Frame::Unentries { .. }
        | Frame::Hands(_)
        | Frame::Ways { .. }
        | Frame::Watched { .. }
        | Frame::Got { .. }
        | Frame::Follow { .. }
        | Frame::SwearBy { .. }
        | Frame::Sworn { .. }
        | Frame::Carries { .. } => true,
        Frame::Hello(_)
        | Frame::Have { .. }
        | Frame::Share(_)
        | Frame::Machine(_)
        | Frame::Start { .. }
        | Frame::Carry { .. }
        | Frame::Run { .. }
        | Frame::HandedOver => false,
    }
}

/// Whether `frame`, the first waiting behind a run that neither
/// [`stands_with_a_run`] nor is what the run itself waits behind, is
/// heard ahead of that run and of the shares and facts before it: a
/// steer, what the other end says of its sessions and its answers
/// ([`jumps_shares`]), and what its link says by itself, the talks it
/// follows, the carries its machine tells of and the lend it hands.
///
/// A run an agent asked on a machine taking a quest's scratch waits
/// for every share said before it, and until this was weighed a steer
/// the person typed to a session there waited with it, as did the
/// answer to a start, which its asker gives up on (our council on
/// #852). None of them reads what a run leaves: a run is one command
/// in a fence, judged by this machine's own records and ledgers, and
/// begins no session a steer could be to, as a start does. Nor does a
/// run read what they leave. A steer passes whoever asks it and
/// whatever it does: it is written to its session's inbox, which the
/// session reads in its own time, so the order of the two frames
/// never said more than that the run was handed on first, and an
/// agent that steers on what a run did waits for the run's answer.
/// The talks followed and the carries told of are said by the link
/// itself, in no order an asker gave: the carries as they change,
/// which stood behind a kept run often enough to hold every steer
/// behind it (our council on #963), and the talks as the link opens,
/// before any run is said over it. A lend is handed as the link comes
/// up, every ten minutes after and within a minute of a cut
/// ([`hands`]), so where shares take minutes one stands behind a kept
/// run as a matter of course, and it held every steer behind it as
/// the carries had. Hearing it gives this machine's node the lend
/// and the feeds handed with it, or takes both back, and hearing a
/// run only hands the run on: a lend handed behind a run was ever
/// taken as the run ran, so a run said before one has no claim on
/// what it leaves or takes away. Each is heard in the order it was
/// handed. Only the run is passed: a lend handed behind anything else
/// that waits, a start, a carry or a take among them, waits the
/// shares out with it, one taken back as much as one given.
///
/// Every other ask follows the run, and nothing passes a run that
/// doesn't pass the shares before it. What stops it must find it
/// begun, and an update restarts the link the run would answer over.
/// A take, an end and a lend pass the shares said before them where
/// no run is kept there ([`heard_ahead`]). Behind one kept they wait
/// those shares out with it, and so does what is said after them, a
/// person's end among them: a take and an end are asked as a run is,
/// and whether their asker meant them to follow the run can't be told
/// here. A lend reads nothing a run leaves and waits all the same:
/// it is left as it was, its case not weighed.
///
/// [`hands`]: crate::link::hands
pub(super) const fn passes_a_run(frame: &Frame) -> bool {
    jumps_shares(frame)
        || matches!(
            frame,
            Frame::Steer { .. } | Frame::Follow { .. } | Frame::Carries { .. } | Frame::Hands(_)
        )
}

/// Whether `frame` stands with a run kept behind shares, so that what
/// [`passes_a_run`] is looked for past it: another run, and what stops
/// a run or a lend. What stops one asks nothing new, and none of the
/// three is taken ahead by this, so each still follows the run or the
/// lend said before it. A run's
/// asker that goes away, as a tool call timing out does, has what
/// stops the run said right behind it, and until this was looked past
/// every steer typed after that waited for the shares again (our
/// council on #963).
pub(super) const fn stands_with_a_run(frame: &Frame) -> bool {
    matches!(
        frame,
        Frame::Run { .. } | Frame::Unrun { .. } | Frame::Feed { .. } | Frame::Unlend { .. }
    )
}

/// Whether `frame` asks something of the end that hears it: a start, a
/// steer, an update, a build to take, a carry, an end, a run, a
/// regrow, or its talks to follow, or a quest its node holds. What stops a run or a
/// lend asks nothing new, and a lend is answered by this machine's
/// lender, which knows the other end by its link.
pub(in crate::link) const fn asks(frame: &Frame) -> bool {
    matches!(
        frame,
        Frame::Start { .. }
            | Frame::Steer { .. }
            | Frame::Update { .. }
            | Frame::Stood { .. }
            | Frame::Stays { .. }
            | Frame::Stops { .. }
            | Frame::StartsOf { .. }
            | Frame::Unbegun { .. }
            | Frame::Regrow { .. }
            | Frame::Weigh { .. }
            | Frame::Stands { .. }
            | Frame::Uses { .. }
            | Frame::JoinBack(_)
            | Frame::Sessions { .. }
            | Frame::Settle { .. }
            | Frame::LayAhead(_)
            | Frame::SettleLanded(_)
            | Frame::Moves { .. }
            | Frame::Lands(_)
            | Frame::Secret { .. }
            | Frame::Take { .. }
            | Frame::Carry { .. }
            | Frame::End { .. }
            | Frame::Run { .. }
            | Frame::Follow { .. }
            | Frame::Hypha { .. }
            | Frame::Senses(_)
            | Frame::Chemosense { .. }
            | Frame::Entries { .. }
    )
}

/// Whether `frame` is what an end says of its sessions or its answer to
/// what the other end asked, none of which a share or the facts said
/// before can be waiting for: as it is said it is sent at once, never
/// kept behind the shares that wait ([`End::say`]), and as it is heard
/// it goes ahead of those before it ([`heard_ahead`]). A message may
/// land before a quest file said ahead of it, which a reader takes as
/// written apart in time, as it is.
///
/// [`End::say`]: crate::link::End::say
pub(in crate::link) const fn jumps_shares(frame: &Frame) -> bool {
    matches!(
        frame,
        Frame::Message { .. }
            | Frame::Presence { .. }
            | Frame::Patch { .. }
            | Frame::Ended { .. }
            | Frame::Away { .. }
            | Frame::Back { .. }
            | Frame::Replies(_)
            | Frame::Ran { .. }
            | Frame::Taken { .. }
            | Frame::FeedTaken { .. }
            | Frame::Lent { .. }
            | Frame::Entered { .. }
            | Frame::Started { .. }
    )
}
