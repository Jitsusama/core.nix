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
// Tried by the words alone it still named one where the start had nowhere to
// begin, the places unlisted or none, so he typed the colon and the foot
// said nothing starts; and tried after the word as typed it named one whose
// colon, typed where the foot said, was a face's eyes against a closing
// bracket (a council, 2026-12-10). So the colon is tried where the foot
// says it goes, and the line asks whether that start would begin anywhere.
// tests/talk-starts.qml holds it to its cases in Qt's own engine.
.pragma library
.import "TalkPuts.js" as Puts
.import "TalkStarts.js" as Starts
.import "TalkWhere.js" as Where

// How many words from the thing on a colon is tried after: one further on
// than the three after the thing sets no task off (TalkAsks.js's AFTER), and
// a few words of marks alone may stand among those, counting as none.
const TRIED = 8;

// What parts one word from the next, as TalkStarts.js parts them.
const BETWEEN = /\s+/u;

// His `word` with a colon typed where the foot says one goes: right after
// the word `bare` of what rounds it, as it is named, so ahead of a bracket
// or a quote that closes it.
function colonIn(word, bare) {
    const ends = word.indexOf(bare) + bare.length;
    return `${word.slice(0, ends)}:${word.slice(ends)}`;
}

// His words `typed` as a line, a colon typed after its word `at`, which is
// `bare` of what rounds it (colonIn).
function withColon(typed, at, bare) {
    return typed.map((word, here) => (here === at ? colonIn(word, bare) : word)).join(" ");
}

// The place his `text` puts, among what is `listed` to start in (`{ wheres,
// cut, zones }`, as TalkStarts.js's placeSaid takes them).
function put(text, listed) {
    return Starts.placeSaid(text, listed?.wheres, listed?.cut === true, listed?.zones);
}

// Whether `tried`, his line with a colon typed in, begins a start at the
// place his line puts as it stands (`now`, put's), or with none put: never
// one that names a place which is none listed, since that start begins
// nowhere, nor one the line says would begin nowhere (`listed.begun`, asked
// with the tried words, where the line gives one): the places not heard,
// none listed, or no place worked out for it.
function startsSame(now, tried, listed) {
    if (!Starts.begins(tried)) {
        return false;
    }
    const then = put(tried, listed);
    return now.place === then.place && now.named === then.named
        && (then.named === "" || then.place !== "")
        && (typeof listed?.begun !== "function" || listed.begun(tried) === true);
}

// Whether his words `typed`, whose thing to start is its word `thing`, put
// something the list of places in hand may not tell from a task's word: a
// word by "in" right after the thing, which is a repository only by the
// list; and, with the places not `known` at all, a //path anywhere past the
// thing, which is a zone put there only where the list holds it, whatever
// word puts it. A list cut short still passes on a //path it doesn't hold
// (TalkStarts.js's placeSaid), so that one is told apart either way.
function putsByList(typed, thing, known) {
    const bare = typed.map(word => Starts.roundedPlace(word).toLowerCase());
    return bare[thing + 1] === "in"
        || (!known && bare.some((word, at) => at > thing && Puts.zoneIn(word) !== ""));
}

// Whether the places count as heard, for what a colon would start: as a
// start's own foot counts them (TalkStarts.js's aheadOf), of how many are
// held (`places`), whether they're asked for now (`asking`) or were
// (`asked`), and why the last ask listed none (`unlisted`). A list held is
// one heard, whatever became of an ask since; with none held, only an ask
// answered with none. Counted unheard after any ask that failed, the hint
// over "in core.nix" stayed withheld with the list in hand, where the
// start's own foot named the place by it (a council, 2026-12-10).
function heard({ places, asking, asked, unlisted }) {
    return places > 0
        || (asking !== true && asked === true && String(unlisted ?? "") === "");
}

// Whether a start the foot would go by `ahead` for (TalkStarts.js's aheadOf),
// among the `places` he may pick from, begins somewhere: at a place worked
// out for it, or by asking him where (TalkWhere.js's asks). With the places
// on their way it isn't known yet, so it's no.
function somewhere(ahead, places) {
    return String(ahead?.place ?? "") !== "" || Where.asks(ahead, places);
}

// The word of `typed`, his words, whose thing to start is its word `thing`,
// that a colon typed after makes a start of them at the place they put
// (startsSame): the first such from the thing on, rounded as a place's name
// is (TalkStarts.js's roundedPlace) and said as the foot says any word of
// his (TalkPuts.js's told), "" where none does. A place is one only by the
// list of them, so where that isn't `listed.heard`, or was `listed.cut`
// short, and his words put something the list in hand may not tell from a
// task's word (putsByList), none is named: what they put may be a place
// the list doesn't hold, and a colon ahead of it would set it off as task.
// Held to "in" with the places unheard, a zone put by "on" was set off so
// before the list landed, and a repository past a list cut short for good
// (a council, 2026-12-10). A word that stands earlier in his line too is
// passed by: the foot would send him to the first of them, another line
// than the one tried.
function colonAfter(typed, thing, listed) {
    const known = listed?.heard === true;
    if ((!known || listed?.cut === true) && putsByList(typed, thing, known)) {
        return "";
    }
    const now = put(typed.join(" "), listed);
    const bare = typed.map(Starts.roundedPlace);
    const last = Math.min(typed.length, thing + TRIED);
    for (let at = thing; at < last; at += 1) {
        const named = Puts.told(bare[at]);
        if (named !== "" && bare.indexOf(bare[at]) === at
            && startsSame(now, withColon(typed, at, bare[at]), listed)) {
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
