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

// What each notice says of its message (Unreads.noticed), kept under the
// notice's id beside the record it was said of, so a notice is worded
// once, as a message is (Unreads.worded), not at every change of the
// history it's in. Wording one is a walk of its text letter by letter,
// and 856 of Joel's 1,000 notices held are Slack's. It stands on the
// shell never changing a notice's record where it is: Notices.qml's took
// keeps a record only while every field of it is as the daemon says, and
// makes a new one otherwise, which is worded anew. Only a record is ever
// asked: what isn't one is neither Slack's nor near any message. A plain
// table, let go of by hand (forgotten), and never a WeakMap keyed by the
// record: Qt 6.12's engine falls over once such a key is collected, its
// table still comparing each key asked for against the one freed, and
// that is the whole shell gone (seen in a check, 2026-12-08).
const sayings = new Map();

function saidBy(notice) {
    const had = sayings.get(notice.id);
    if (had !== undefined && had.of === notice) {
        return had.said;
    }
    const said = Unreads.noticed(notice);
    sayings.set(notice.id, { of: notice, said });
    return said;
}

// How many more sayings than notices held are kept before those of
// notices gone are let go: the daemon lets its oldest go as new ones
// come, one at a time, so they're let go together now and then.
const SPARE = 64;

// Lets go of what is kept of each notice no longer among `notices`, and
// of a record since said anew. Answers how many sayings are kept.
function forgotten(notices) {
    if (sayings.size > notices.length + SPARE) {
        const held = new Map(notices.map(notice => [notice?.id, notice]));
        for (const id of [...sayings.keys()]) {
            if (held.get(id) !== sayings.get(id).of) {
                sayings.delete(id);
            }
        }
    }
    return sayings.size;
}

// The messages held by who said them, since a notice is only ever of one
// its sender said.
function bySender(held) {
    const by = new Map();
    for (const one of held) {
        const theirs = by.get(one.who);
        if (theirs === undefined) {
            by.set(one.who, [one]);
        } else {
            theirs.push(one);
        }
    }
    return by;
}

// The messages, of those `by` their senders, a notice could be of.
function couldBe(notice, by) {
    const said = saidBy(notice);
    return said === null ? []
        : (by.get(said.who) ?? []).filter(one => Unreads.isNoticed(said, one));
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
// worded, nor a message no notice could be of by its sender, its time and
// its place, nor any while none held was read in Slack. The daemon lets
// every message go when it stops answering and holds 400 anew after.
function readInSlack(notices, all) {
    forgotten(notices ?? []);
    const unread = (notices ?? []).filter(
        notice => notice?.read !== true && Unreads.isSlacks(notice));
    if (unread.length === 0) {
        return [];
    }
    const held = (all ?? []).filter(Unreads.listable);
    if (!held.some(one => one.done?.how === "readInSlack")) {
        return [];
    }
    const by = bySender(held);
    const keyOf = one => `${one.channel}:${one.ts}`;
    const alone = [];
    for (const notice of unread) {
        const could = couldBe(notice, by);
        if (could.length === 1 && Unreads.readAfter(could[0], saidBy(notice).at)) {
            alone.push({ id: notice.id, of: could[0] });
        }
    }
    // A notice's own time, not yet what it says, tells whether it's near.
    const near = notice => alone.some(each => Unreads.raisedFor(notice?.at, each.of));
    const claimed = new Map(alone.map(each => [keyOf(each.of), 0]));
    for (const notice of alone.length === 0 ? [] : notices.filter(near)) {
        for (const one of couldBe(notice, by)) {
            if (claimed.has(keyOf(one))) {
                claimed.set(keyOf(one), claimed.get(keyOf(one)) + 1);
            }
        }
    }
    return alone.filter(each => claimed.get(keyOf(each.of)) === 1).map(each => each.id);
}
