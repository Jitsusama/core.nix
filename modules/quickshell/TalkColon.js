// What the foot of Super+S's talk line says over a line that names a thing to
// start yet asks, so is the void's (TalkStarts.js's begins): that it goes to
// the void for asking and, where a colon typed after one of its words would
// make a start of it at the place it puts, after which word. The foot said
// what it says over any line, so a task that only bore a mark, as "mend the
// a ?? b fallback" does, read as a start until none came; then it named the
// thing whatever the line, which was false over one whose colon there starts
// nothing, "start a cell or wait?", and followed over one that puts a place,
// "start a cell in core.nix to mend the a ?? b fallback", set the place off
// as task and started the cell where the session works (councils,
// 2026-12-10). So the colon is tried, never reasoned: the word named is one
// the line with a colon after it begins a start by, at the same place.
// tests/talk-starts.qml holds it to its cases in Qt's own engine.
.pragma library
.import "TalkPuts.js" as Puts
.import "TalkStarts.js" as Starts

// How many words from the thing on a colon is tried after: one further on
// than the three after the thing sets no task off (TalkAsks.js's AFTER), and
// a few words of marks alone may stand among those, counting as none.
const TRIED = 8;

// What parts one word from the next, as TalkStarts.js parts them.
const BETWEEN = /\s+/u;

// His words `typed` as a line, a colon typed after its word `at`.
function withColon(typed, at) {
    return typed.map((word, here) => (here === at ? `${word}:` : word)).join(" ");
}

// The place his `text` puts, among what is `listed` to start in (`{ wheres,
// cut, zones }`, as TalkStarts.js's placeSaid takes them).
function put(text, listed) {
    return Starts.placeSaid(text, listed?.wheres, listed?.cut === true, listed?.zones);
}

// Whether `tried`, his line with a colon typed in, begins a start at the
// place his line `text` puts as it stands, or with none put: never one that
// names a place which is none listed, since that start begins nowhere.
function startsSame(text, tried, listed) {
    if (!Starts.begins(tried)) {
        return false;
    }
    const now = put(text, listed);
    const then = put(tried, listed);
    return now.place === then.place && now.named === then.named
        && (then.named === "" || then.place !== "");
}

// The word of `typed`, his words, whose thing to start is its word `thing`,
// that a colon typed after makes a start of them at the place they put
// (startsSame): the first such from the thing on, rounded as a place's name
// is (TalkStarts.js's ROUND_PLACE) and said as the foot says any word of
// his (TalkPuts.js's told), "" where none does. A repository is a place only by
// the list of them, so where that isn't `listed.heard` and his words put
// something by "in", none is named: the word after it may be one, and a
// colon ahead of it would set it off as task.
function colonAfter(typed, thing, listed) {
    const by = String(typed[thing + 1] ?? "").toLowerCase().replace(Starts.ROUND_PLACE, "");
    if (listed?.heard !== true && by === "in") {
        return "";
    }
    const text = typed.join(" ");
    const last = Math.min(typed.length, thing + TRIED);
    for (let at = thing; at < last; at += 1) {
        const named = Puts.told(typed[at].replace(Starts.ROUND_PLACE, ""));
        if (named !== "" && startsSame(text, withColon(typed, at), listed)) {
            return named;
        }
    }
    return "";
}

// What the foot says over `text`, in `words` (the line's own), "" over a
// line that names no thing to start or begins a start: `asksVoidColon`
// with the word a colon goes after (colonAfter) where one would start it,
// and else `asksVoid`, that it asks the void, alone.
function saidAsking(text, words, listed) {
    if (!Starts.names(text) || Starts.begins(text)) {
        return "";
    }
    const typed = String(text ?? "").trim().split(BETWEEN);
    const after = colonAfter(typed, Starts.thingIn(typed.map(word => word.toLowerCase())), listed);
    return after === "" ? String(words?.asksVoid ?? "")
        : String(words?.asksVoidColon ?? "").replace("{after}", () => after);
}
