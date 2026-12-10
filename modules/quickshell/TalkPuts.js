// Where the words of a start typed on Super+S's talk line put a place, for
// TalkStarts.js's placeSaid: the word standing right after the thing they
// start, and a listed zone further on. Read wherever one stood in his words,
// a file's path or a link in the task stopped a start that had a place, and a
// repository's name after any "in" moved one ("in the world", a council,
// 2026-12-10). So these read a place only where his words put it, and what
// that word names is placeSaid's to say. tests/talk-starts.qml holds them to
// its cases through placeSaid, in Qt's own engine.
.pragma library

// A zone's //path as he may type one: its steps plain and two or more, so a
// comment's "//TODO" in his words names none.
const ZONE_SAID = /^\/\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)+$/u;

// The words that put a place right after the thing a line starts, as "start
// a cell for the //areas/reef zone", and the two that put one further on, in
// its task: "mend the merge in //areas/reef".
const PUTS = ["in", "at", "on", "for", "inside", "under"];
const PUTS_LATER = ["in", "inside"];

// The slashes a //path may end by as he types it.
const ENDING_SLASHES = /\/+$/u;

// A word of his as a zone's //path, its ending slashes gone, "" for a word
// that's none: one that doesn't open with //, or is nothing after it.
function zoneIn(word) {
    const path = String(word ?? "").replace(ENDING_SLASHES, "");
    return path.startsWith("//") && path.length > 2 ? path : "";
}

// Whether `zone` is the shape of a zone's //path (ZONE_SAID), which alone
// may be passed on to the node unlisted.
function shaped(zone) {
    return ZONE_SAID.test(zone);
}

// Where his words put a place right after the thing they start, at `thing`
// of `words`: `{ word, by }`, the word standing there, past a word that puts
// one and a "the", and the word that put it, "" for none.
function putAfter(words, thing) {
    const lead = String(words[thing + 1] ?? "").toLowerCase();
    const by = PUTS.includes(lead) ? lead : "";
    const from = thing + (by === "" ? 1 : 2);
    const past = String(words[from] ?? "").toLowerCase() === "the" && by !== "" ? 1 : 0;
    return { word: String(words[from + past] ?? ""), by };
}

// The listed zone of `known` his `words` put a place at further on than
// `from`, in the task: the first that stands right after "in" or "inside",
// a "the" between them or not, "" for none.
function putLater(words, from, known) {
    for (let at = from; at < words.length; at += 1) {
        const zone = zoneIn(words[at]);
        const before = String(words[at - 1] ?? "").toLowerCase();
        const by = before === "the" ? String(words[at - 2] ?? "").toLowerCase() : before;
        if (zone !== "" && known.includes(zone) && PUTS_LATER.includes(by)) {
            return zone;
        }
    }
    return "";
}

// A zone's //path's last step, which the node also takes for its name.
function lastStep(zone) {
    return String(zone).split("/").pop();
}

// The one zone of `known` that ends as `zone` does, "" for none or several:
// what he may have meant by one that's none listed. A zone listed twice,
// by a checkout here and by the node, is one.
function nearOf(zone, known) {
    const alike = known.filter((one, at) => known.indexOf(one) === at
        && lastStep(one) === lastStep(zone));
    return alike.length === 1 ? alike[0] : "";
}
