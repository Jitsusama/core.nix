// Which of Slack's own desktop notices are of a message read in Slack, so
// the shell reads them too (SlackUnreads.qml's readThere). Kept apart from
// what Slack's daemon holds (SlackUnreads.js), whose words for a notice
// and a message it reads, since it's asked at every change of the
// notices' history, the launcher open or shut, and must do next to nothing
// when nothing new could be read: asked of every notice held at each
// change, it took 177 to 634 ms of nine of Joel's openings on 7 December,
// said only as the notices' line's own keeping.
.pragma library
.import "SlackUnreads.js" as Unreads

// What each notice says of its message (Unreads.noticed), kept by the
// notice: the shell keeps a notice's record until the daemon says it anew
// (Notices.qml's made), so a notice is worded once, as a message is
// (Unreads.worded), not at every change of the history it's in. Wording
// one is a walk of its text letter by letter, and 856 of Joel's 1,000
// notices held are Slack's.
const sayings = new WeakMap();

function saidBy(notice) {
    if (notice === null || typeof notice !== "object") {
        return null;
    }
    let said = sayings.get(notice);
    if (said === undefined) {
        said = Unreads.noticed(notice);
        sayings.set(notice, said);
    }
    return said;
}

// The messages held (each Unreads.worded) by who said them, since a
// notice is only ever of one its sender said.
function bySender(held) {
    const by = new Map();
    for (const each of held) {
        const theirs = by.get(each.one.who);
        if (theirs === undefined) {
            by.set(each.one.who, [each]);
        } else {
            theirs.push(each);
        }
    }
    return by;
}

// The messages, of those `by` their senders, a notice could be of.
function couldBe(notice, by) {
    const said = saidBy(notice);
    return said === null ? []
        : (by.get(said.who) ?? []).filter(each => Unreads.isNoticed(said, each));
}

// The ids of Slack's own notices still unread whose message the daemon
// says was read in Slack, so each is read in Notices too (Joel,
// 2026-11-08: "i shouldn't be required to mark a notice as read if I
// looked at the slack message in slack"). `all` are every message the
// daemon holds, read or not (SlackUnreads.qml's messages), or null while
// it doesn't hold every one. Nothing is read on a guess: a notice is read
// only where it could be one message alone, that one read in Slack after
// the notice came (the daemon looks only now and then, so a notice that
// came later is of another it hasn't heard yet), and no other notice,
// read or not, could be of it too. Only the notices still unread are
// matched against the messages, and the rest only where one of those
// found its message, and then only those come as Slack would raise one of
// it, which their time alone says: a notice read long since is never
// worded.
function readInSlack(notices, all) {
    const unread = (notices ?? []).filter(
        notice => notice?.read !== true && Unreads.isSlacks(notice));
    if (unread.length === 0) {
        return [];
    }
    const held = (all ?? []).filter(Unreads.listable).map(Unreads.worded);
    if (!held.some(each => each.one.done?.how === "readInSlack")) {
        return [];
    }
    const by = bySender(held);
    const alone = [];
    for (const notice of unread) {
        const of = couldBe(notice, by);
        if (of.length === 1 && Unreads.readAfter(of[0].one, notice.at)) {
            alone.push({ id: notice.id, of: of[0] });
        }
    }
    const claimed = new Map(alone.map(each => [each.of, 0]));
    const near = notice => alone.some(each => Unreads.raisedFor(notice?.at, each.of.one));
    for (const notice of alone.length === 0 ? [] : notices.filter(near)) {
        for (const each of couldBe(notice, by)) {
            if (claimed.has(each)) {
                claimed.set(each, claimed.get(each) + 1);
            }
        }
    }
    return alone.filter(each => claimed.get(each.of) === 1).map(each => each.id);
}
