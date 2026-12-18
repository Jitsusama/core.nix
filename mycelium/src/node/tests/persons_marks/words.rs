//! The words each ask of a mark is refused in, once, as the page of
//! the protocol says them: the cases hold a node's answers to these.
//! The page's table is laid from them by hand, a row each in their
//! order here, and no case reads it: a test of the library's may
//! read no page. Where a refusal names its asker's process, a
//! session, an address or this machine, the page writes `PID`,
//! `SESSION`, `ADDRESS` or `HERE` in its place ([`naming`]); where
//! one of a pick passed on names the machine the pick was made on
//! or the machine its session lives on, `MACHINE` or `THERE`.

/// A `Typed` that names less than its three words.
pub(super) const TYPED_ALL: &str = "`Typed` names a session, a sha and a time, as {\"session\", \
                                    \"sha\", \"at\"}, and this doesn't: say all three";

/// A `session` that is no session's id.
pub(super) const SESSION: &str = "`session` is a session's id in 1 to 256 bytes, and this isn't \
                                  one: say the id its presence says";

/// A `sha` that is no sum.
pub(super) const SHA: &str = "`sha` is a SHA-256 in 64 lowercase hex digits, and this isn't one: \
                              say the SHA-256 of the words' bytes in lowercase hex";

/// An `at` that is no time, or is far from the node's clock.
pub(super) const AT: &str = "`at` is when the line was typed, in whole milliseconds since 1970 \
                             and within 60 seconds of this node's clock, and this isn't: say \
                             `Typed` as the line is typed";

/// A line said typed by an asker the kernel names no process for.
pub(super) const UNNAMED: &str = "the node can't tell which process is at the other end, so it \
                                  marks no line typed: say it from the session's own pi on this \
                                  machine";

/// A line said typed by any process but its session's own pi.
pub(super) const NOT_ITS_PI: &str = "process PID isn't the pi this node proves owns SESSION, so \
                                     it marks no line typed for it: only that session's own pi \
                                     says `Typed`, never a command it runs";

/// An asker whose number another process may have taken.
pub(super) const TAKEN: &str = "the process that asked can't be told from one that took its \
                                number since: say it again on a new connection";

/// An asker nothing is proved of, for want of a look in time.
pub(super) const NO_LOOK: &str = "this node's look at its processes gave no answer in time, so \
                                  who asks isn't proved: ask again";

/// A line said typed on a worker's connection that holds no presence.
pub(super) const NO_PRESENCE: &str = "a line is said typed on the connection that holds its \
                                      session's presence, and this one holds none: say `Typed` \
                                      after that session's `Presence`";

/// A line said typed on a worker's connection for another's session.
pub(super) const NOT_HELD: &str = "SESSION isn't the session this connection holds, so no line \
                                   is marked typed for it: say `Typed` on the connection that \
                                   holds its presence";

/// A `WasTyped` that names no sum.
pub(super) const WAS_TYPED_SHA: &str = "`WasTyped` names a sha, as {\"sha\"}, and a session \
                                        beside it or none, and this doesn't: say the sum asked of";

/// A `WasTyped` that names a key beside its two.
pub(super) const WAS_TYPED_MORE: &str = "`WasTyped` names a sha and a session and nothing else, \
                                         and this names more: say those two alone";

/// An `address` that is none.
pub(super) const ADDRESS: &str = "`address` is an address a steer reaches, of letters and digits \
                                  alone, and this isn't one: say the one the inbox is named by";

/// A `name` that is no file's.
pub(super) const NAME: &str = "`name` is a steer's file's name as it was delivered, in 1 to 128 \
                               bytes with no `/`, and this isn't one: say the file's own name";

/// A `WasSteered` that names less than its three words.
pub(super) const WAS_STEERED_ALL: &str = "`WasSteered` names an address, a name and a sha, as \
                                          {\"address\", \"name\", \"sha\"}, and this doesn't: say \
                                          all three";

/// A steer asked of by an asker the kernel names no process for.
pub(super) const UNNAMED_ASKS: &str = "the node can't tell which process is at the other end, so \
                                       it is told nothing of a steer: ask from the session's own \
                                       pi on this machine";

/// A steer asked of by any process but the pi of a session it was
/// sent to.
pub(super) const NOT_GOING_BY: &str = "process PID isn't the pi this node proves goes by \
                                       ADDRESS, so it is told nothing of a steer sent there: ask \
                                       from that session's own pi";

/// A steer asked of on a worker's connection that holds no presence
/// going by its address.
pub(super) const NONE_GOES_BY: &str = "this connection holds no presence that goes by ADDRESS, \
                                       so it is told nothing of a steer sent there: ask on the \
                                       connection that holds that session's presence";

/// A `WasStarted` that names less than its two words.
pub(super) const WAS_STARTED_ALL: &str = "`WasStarted` names a session and a sha, as \
                                          {\"session\", \"sha\"}, and this doesn't: say both";

/// A start asked of by an asker the kernel names no process for.
pub(super) const UNNAMED_STARTED: &str = "the node can't tell which process is at the other \
                                          end, so it is told nothing of a start: ask from the \
                                          session's own pi on this machine";

/// A start asked of by any process but the pi of the session it
/// asks for.
pub(super) const NOT_ITS_PI_STARTED: &str = "process PID isn't the pi this node proves owns \
                                             SESSION, so it is told nothing of its start: ask \
                                             from that session's own pi";

/// A start asked of on a worker's connection that holds no presence
/// of the session it asks for.
pub(super) const NOT_HELD_STARTED: &str = "SESSION isn't the session this connection holds, so \
                                           it is told nothing of its start: ask on the \
                                           connection that holds its presence";

/// A `SteerCrossed` that names less than its five words.
pub(super) const CROSSED_ALL: &str = "`SteerCrossed` names where a steer crossed from, its \
                                      address, its name, its sha and whether it was typed, and \
                                      this doesn't: say all five";

/// A `from` that is no machine's name.
pub(super) const FROM: &str = "`from` is the machine a steer crossed from, by its name, and this \
                               is no machine's name: say the machine at the link's other end";

/// A `surface` that is no word a surface is named by.
pub(super) const SURFACE: &str = "HERE takes no such `surface`: it is which of the person's \
                                  surfaces asked a steer, in 1 to 32 lowercase letters. Say the \
                                  word its node proved, or leave it out";

/// A steer said crossed by any asker but the end of the maker's link.
pub(super) const UNPROVED_END: &str = "HERE marks a steer that crossed only for the end of its \
                                       link with the machine that made it, and this asker isn't \
                                       proved that end: deliver it unmarked";

/// A `SteerPassed` that names less than its four words.
pub(super) const PASSED_ALL: &str = "`SteerPassed` names where a pick was made, the address \
                                     and the machine it is for, and the pick, and this \
                                     doesn't: say all four";

/// A `steer` that is no object, or is written in more than its
/// bound.
pub(super) const PASSED_STEER: &str = "`steer` is the pick as it was said, an object written \
                                       in at most 16384 bytes, and this isn't one: say the pick \
                                       the link's other end said";

/// An `on` that is no machine's name.
pub(super) const PASSED_ON: &str = "`on` is the machine a passed pick is for, by its name, and \
                                    this is no machine's name: say the machine the session's \
                                    stub names";

/// A pick handed on by any asker but the end of the link with the
/// machine it was made on.
pub(super) const UNPROVED_PASSER: &str = "HERE passes a pick on only for the end of its own \
                                          link with the machine it was made on, and this asker \
                                          isn't proved that end: answer on THERE";

/// A pick made on a machine this node didn't dial by a line that
/// names it.
pub(super) const UNDIALLED: &str = "HERE takes no pick from MACHINE, which it didn't dial \
                                    itself by a line of its SSH file: answer on THERE";

/// A pick the node of the machine it was made on didn't say it saw
/// the person's own login make, or that is another writer's.
pub(super) const UNSEEN: &str = "MACHINE's node didn't say it saw the person's own login make \
                                 this pick, so HERE passes it on to nobody: answer on THERE";

/// A pick that bears no surface the node of the machine it was made
/// on proved made it, as a bare command's bears none.
pub(super) const UNPROVED_SURFACE: &str = "MACHINE's node didn't say which surface of the \
                                           person's made this pick, so HERE passes it on to \
                                           nobody: pick it on the desk's row, or answer on \
                                           THERE";

/// What is handed on as a pick and is none: words, an answer in
/// words, or a word no pick says.
pub(super) const NO_PICK: &str = "only the shown choices can be picked from here, and this is \
                                  no pick of one: say it on THERE";

/// A pick for a session this node holds none of on that machine.
pub(super) const GONE: &str = "this changed since you saw it, and HERE holds no session going \
                               by ADDRESS on THERE: look at what your desk shows now";

/// A pick of an ask or a look its session shows no more, or shows
/// anew.
pub(super) const CHANGED: &str = "this changed since you saw it, and ADDRESS no longer asks \
                                  what this pick answers: pick again from what it shows now";

/// A pick of a choice its ask doesn't show, or of a look by any
/// word but `seen`.
pub(super) const UNSHOWN: &str = "only the shown choices can be picked from here, and ADDRESS \
                                  shows no such choice: pick one it shows, or answer on THERE";

/// A pick that answers an approval, or a call held for the person.
pub(super) const APPROVAL: &str = "ADDRESS asks an approval, and HERE passes a yes on from no \
                                   other machine: approve on THERE";

/// Every refusal the page says, in the order of its rows.
pub(super) const ALL: [&str; 38] = [
    TYPED_ALL,
    SESSION,
    SHA,
    AT,
    UNNAMED,
    NOT_ITS_PI,
    TAKEN,
    NO_LOOK,
    NO_PRESENCE,
    NOT_HELD,
    WAS_TYPED_SHA,
    WAS_TYPED_MORE,
    ADDRESS,
    NAME,
    WAS_STEERED_ALL,
    UNNAMED_ASKS,
    NOT_GOING_BY,
    NONE_GOES_BY,
    WAS_STARTED_ALL,
    UNNAMED_STARTED,
    NOT_ITS_PI_STARTED,
    NOT_HELD_STARTED,
    CROSSED_ALL,
    FROM,
    SURFACE,
    UNPROVED_END,
    PASSED_ALL,
    PASSED_STEER,
    PASSED_ON,
    UNPROVED_PASSER,
    UNDIALLED,
    UNSEEN,
    UNPROVED_SURFACE,
    NO_PICK,
    GONE,
    CHANGED,
    UNSHOWN,
    APPROVAL,
];

/// `refusal` as a node says it of the process `pid` and of `named`,
/// the session, the address or the machine it names.
pub(super) fn naming(refusal: &str, pid: i32, named: &str) -> String {
    let said = refusal.replace("PID", &pid.to_string());
    // One refusal names one of them, and a name may hold another's word.
    let written = ["SESSION", "ADDRESS", "HERE"];
    match written
        .into_iter()
        .find(|written| refusal.contains(written))
    {
        Some(written) => said.replace(written, named),
        None => said,
    }
}
