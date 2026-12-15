.pragma library
.import "SessionStarts.js" as SessionStarts

// What the node's program says of what is held on this machine, as
// Sessions.qml reads it: a listing before it begins a session beside
// what may be held already (SessionStarts.js's holdsAsked asks it, and
// holdResuming reads the holds it names), and a listing and then the
// word of the one hold where it looks for a session begun with no
// window that ended unseen (endsLooked). The halves of any ask's
// program are joined here too (joiner), since how a listing ended is
// one of them and each reading below rests on it.

// Why a listing that printed `listed`, and whose program ended as
// `ended`, tells nothing of what is held, and "" where it tells: it had
// no answer (null), or it ended as other than done and so listed none,
// or fewer than are held, as the node's does where its folder of holds
// can't be read (77). Read by its words alone, such a listing said
// nothing is held, and a second session was begun beside one held
// still. One whose end isn't said, as one that couldn't be run at all
// tells none, is read by its words.
function unlisted(listed, ended) {
    if (listed === null) {
        return "what is held here listed to no answer";
    }
    return typeof ended === "number" && ended !== 0
        ? `the listing of what is held here failed, ending ${ended}` : "";
}

// Whether a listing that printed `listed`, its program ending as
// `ended`, ran and ended as done: words it printed and the end 0, by
// their shape, so one that couldn't be run at all, which prints nothing
// and says no end, and one with an end and no words are both refused.
// Such a listing is not whole for that: the node's passes a hold over
// in silence where its record can't be read as it looks, so one that
// names a hold no more says only to ask of that hold (oneAsked), and
// one that didn't run says not even that.
function ran(listed, ended) {
    return typeof listed === "string" && ended === 0;
}

// Takes each half of an ask's program as it is known, by its name and
// what it is, and tells `tell` the three once, when the last is in:
// what it printed, how it ended and what it wrote of its failing. Which
// of its end and its streams' closes is said first is not promised.
// Nothing printed is known as "" and an end as done as 0, so neither is
// read as unsaid; a half said again, or one of another name, changes
// nothing.
function joiner(tell) {
    const known = { printed: null, ended: null, said: null };
    return (half, value) => {
        if (known[half] !== null) {
            return;
        }
        known[half] = value;
        if (known.printed !== null && known.ended !== null && known.said !== null) {
            tell(known.printed, known.ended, known.said);
        }
    };
}

// The ids of the holds the listing that printed `listed` names, each a
// hold's own id as the node answers a start with it: what a hold's
// command names moves on as its pi does, so a session begun is looked
// for by the hold it was begun in.
function ids(listed) {
    return String(listed ?? "").split("\n").map(line => SessionStarts.recordOf(line)?.id)
        .filter(id => typeof id === "string");
}

// What asks the node of the one hold `hold` that `realm` holds here.
function oneAsked(realm, hold) {
    return SessionStarts.holdsAsked(realm).concat([hold]);
}

// Whether `said`, what the ask of the one hold `hold` wrote of its
// failing, says it ended: the node's own word of how its holder kept
// it ended (`nothing is held as ID: it exited 1 at ...`). Its other
// word (`nothing is held as ID; ...`) is what it says of a hold its
// listing passed over as well, so it tells nothing, and nor does an
// ask that wrote none. Nor does its word that how it ended can't be
// read, which it says wherever the kept end won't open, one being
// there or not: what shut a hold's record to its listing shuts that
// too, and taken as an end it let go a session whose pi was loading.
// The node's own cases hold the first two words (mycelium/tests/ended.rs).
function endedSaid(said, hold) {
    const word = `nothing is held as ${hold}: it `;
    return String(said ?? "").split("\n").some(line => {
        const at = line.indexOf(word);
        return at >= 0 && !line.startsWith("ended, but how can't be read", at + word.length);
    });
}

// Those of `begun`, the sessions begun with no window that are looked
// for, by id, that a later begin laid a mark of its own for in
// `marks`. One whose mark only went is looked for still: a pi that
// says it ended as it started takes its mark with it, and let go with
// that mark its end was said at no foot.
function unmarked(begun, marks) {
    return Object.keys(begun)
        .filter(id => marks[id] !== undefined && marks[id] !== begun[id].mark);
}
