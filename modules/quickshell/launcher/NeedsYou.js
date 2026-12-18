// What one of For You's to-dos says in its note (launcher/Now.qml's item),
// out of what its owner wrote of it through mesh_wait (Waiting.js reads
// which stand), so its own words for when and how long it has waited are
// shown on every item (docs/design.md, As deep as the deepest; VKCF3Z's
// grading, 2026-11-07: raisedAt was only sorted by, and when shown only
// while an item wasn't ready). Its drawer is For You's (Now.qml's
// drawerOf). Kept apart from the view, so the `needs-you-is-true` check
// runs it in Qt's own engine (tests/waiting-on-you.qml). Every word comes
// from the vocabulary, passed in as `said`; what the view works out
// itself, a time as the clock says it, comes in as `told`.
.pragma library
.import "Ago.js" as Ago

// How long an item has waited since its owner raised it, as the launcher
// says a span (Ago.js): "12 min", "15 h", "3 d"; "" for one that says no
// time.
function waited(raisedAt, now) {
    const at = Date.parse(raisedAt ?? "");
    return Number.isNaN(at) ? "" : Ago.span(at, now);
}

// A phrase of the vocabulary's, its blanks filled.
function fill(words, blanks) {
    let filled = words ?? "";
    for (const key of Object.keys(blanks)) {
        filled = filled.replace(`{${key}}`, blanks[key]);
    }
    return filled;
}

// A run of spaces and line ends, which a session's own words may hold
// and a note says as one space.
const SPACES = /\s+/g;

// mesh_wait's word for an item Joel can do now, which one ready already
// says by its hue, so it's no reason of its own (VKCF3Z, 2026-11-08).
const NOW = "now";

// Its owner's own words for when, or "".
function whenOf(each) {
    return typeof each.when === "string" ? each.when.trim() : "";
}

// The vocabulary's word for each thing a to-do asks (WaitingWord.js's
// asksOtherwise names them).
const ASKS = { title: "askTitle", steps: "askSteps", at: "askAt", deadline: "askDeadline",
    done: "askDone" };

// The things a to-do asks that are `named`, in the vocabulary's words, as
// one list: "its steps", "its title and its steps".
function listed(named, said) {
    const names = named.map(one => said[ASKS[one]] ?? one);
    return names.length === 1 ? names[0]
        : fill(said.askAnd, { all: names.slice(0, -1).join(", "), last: names[names.length - 1] });
}

// What of one Joel never answered asks him to do otherwise than when it
// first asked, by name (WaitingAsked.js's `changed`: its title, its
// steps, how it's known done; never its time or deadline), or "" where
// nothing has. It had a notice for each change, and a notice with no row
// that says why would read as a bell for nothing (Y2YBTS, 2026-12-18).
// In the words a return's changed ask is said by, and claiming nothing of
// what he saw (O3RDTN, 2026-12-18).
function changedWhy(changed, said) {
    return (changed ?? []).length === 0 ? ""
        : fill(said.changedUnanswered, { changed: listed(changed, said) });
}

// Why one Joel answered waits again (Waiting.js's `back`), or "" for
// one that isn't back: its owner raised it anew since his word, or what
// of its ask reads otherwise than his word was given on, each by name,
// his word a done, a put-off or a clear (WaitingCleared.js); or its
// session turned his done back (WaitingAfar.js's backOf), in the words
// an ask's row says the same of an answer; that session's own why is
// the note's to say, last (`theirWhy`). One back for both says both,
// what changed by name: the two ring as one bell, the turning's, so the
// note is where he reads that its ask changed too (DM2UB0's ruling).
// Before 2026-12-17 such a row came back saying nothing of why, so it
// read as the one he had answered (0AC8C136's ask).
function backWhy(back, said) {
    if ((back ?? null) === null) {
        return "";
    }
    const word = back.how === "done" ? "Done" : back.how === "clear" ? "Cleared" : "PutOff";
    const turned = (back.turned ?? null) !== null;
    if (turned && back.changed.length === 0) {
        return said.backTurned ?? "";
    }
    if (!turned && back.anew) {
        return said[`backAnew${word}`] ?? "";
    }
    if (!turned && back.changed.length === 0) {
        return said[`backUnread${word}`] ?? "";
    }
    const changed = listed(back.changed, said);
    return fill(turned ? said.backTurnedChanged : said[`backChanged${word}`], { changed });
}

// Why the session of one back under his done turned that done back, in
// that session's own words, their line ends and runs of spaces said as
// one space; "" where it gave none, or the row is back otherwise.
function theirWhy(back) {
    return String(back?.turned?.why ?? "").replace(SPACES, " ").trim();
}

// The states of an item's owner its side says, each by the name of the
// vocabulary's word for it: its session ended, its quest concluded, or,
// of one a session on another machine says, that session out of reach
// (the to-do daemon's `unheard`; DM2UB0, 2026-12-17), in the words the
// launcher says that of any session in.
const OWNERS = { ended: "ended", concluded: "concluded", unheard: "outOfReach" };

// The vocabulary's word for where his done on a to-do a session on
// another machine says stands (WaitingAfar.js's answeredOf), by that.
const STANDS = { owed: "doneOwed", handed: "doneHanded", resting: "doneResting" };

// Which state of an item's owner its side says, by the word's name; ""
// while it's there to be got to.
function ownerWord(each) {
    return OWNERS[each.owner?.state] ?? "";
}

// What History's done row of a to-do says at its side: where his done
// stands (`stands`) while it hasn't reached its session, rests for one
// that ended or its session has said nothing of it, first, so it's the
// last to give way, then
// `side`, that he said it and when, as every done row says (DM2UB0 and
// Y2YBTS, 2026-12-18). One whose session has said of it, and the folder's
// own, say `side` alone.
function doneSide(stands, said, side) {
    const where = said[STANDS[stands]] ?? "";
    return [where, side].filter(part => part !== "").join(" \u00b7 ");
}

// Whether an item is one a session out of reach says that still waits
// on him: a done he gives is kept by the to-do daemon and sent once that
// session is back, so it's watched, and its note says so.
function keptFor(each) {
    return each.owner?.state === "unheard" && each.far?.done === false;
}

// Its note (VKCF3Z, 2026-11-07): that it's back under his word and why,
// or, never answered, what it asks otherwise than when it first asked,
// first, so it's the last to give way; whose it is, the title of the
// session behind it (`told.whose`), where one is, since no heading says
// so (O3RDTN, 2026-12-18); its owner's words for when, unless its
// side already says them or they're "now" for one ready; that nobody's
// watching it, when only Joel can say it's done and its session has gone,
// which one out of reach hasn't;
// how long it has waited, so it gives way early as the note is cut from
// its end; that a done is kept for one out of reach (Y2YBTS, 2026-12-18);
// and, last of all, a session's own why for turning his done
// back, the one part with no bound he can trust, so what gives way is
// that and never the wait (Y2YBTS, 2026-12-17). When it's for and by, and the machine it's
// done on, are its drawer's facts, said there alone (Y2YBTS, 2026-11-08).
// One that says none of it, from a file older than mesh_wait's, says why
// it waits instead. `told` is { watched, side, ready, now, changed,
// whose }: whether anything will see it done, the side it shows, whether
// Joel can do it now, the time now, which things it asks changed since it
// first asked, none for one back under his word, as the two never stand
// together, and the title of the session behind it, "" or left out for
// one of his own.
function note(each, said, told) {
    const when = whenOf(each);
    const why = backWhy(each.back, said);
    const lead = why === "" ? changedWhy(told.changed, said) : fill(said.back, { why });
    const parts = [
        when !== "" && when !== told.side && !(told.ready && when === NOW) ? when : "",
        told.watched || each.owner?.state === "unheard" ? "" : said.nobody
    ].filter(part => part !== "");
    const rest = lead === "" && parts.length === 0 && each.v !== 2
        && typeof each.why === "string" ? [each.why] : parts;
    const words = [lead, String(told.whose ?? "")].concat(rest);
    const span = waited(each.raisedAt, told.now);
    const theirs = theirWhy(each.back);
    return words.concat(span === "" ? [] : [fill(said.waitedFor, { span })],
        keptFor(each) ? [said.doneKept ?? ""] : [],
        theirs === "" ? [] : [theirs]).filter(part => part !== "").join(" \u00b7 ");
}
