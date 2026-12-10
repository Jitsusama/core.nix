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

// What may stand between the word that puts a place and the place itself:
// whose it is and what he calls it, as "in the zone //areas/reef" and "in my
// repo world". Put one word later, a place named none, and the start began
// where the session worked (a council, 2026-12-10).
const LEADS = ["the", "my", "our", "this", "that", "a", "zone", "repo", "repository",
    "folder", "directory", "checkout", "place"];

// The slashes a //path may end by as he types it.
const ENDING_SLASHES = /\/+$/u;

// A //path of plain characters alone, none parting words or unseen: what a
// zone's name is, so none spaced or marked reaches the foot or the void.
const PLAIN_PATH = /^\/\/[\x21-\x7e]+$/u;

// What isn't plain in a word, and the most of one that's said.
const UNPLAIN = /[^\x21-\x7e]/gu;
const MOST_SAID = 120;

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

// Whether `zone` is a //path of plain characters alone (PLAIN_PATH).
function plain(zone) {
    return PLAIN_PATH.test(String(zone ?? ""));
}

// A word of his as it's said back to him and told the void: what isn't
// plain in it a question mark each, and no more than MOST_SAID of it, so a
// path he pasted with a mark unseen or a line's length in it stays a word.
function told(word) {
    return String(word ?? "").replace(UNPLAIN, "?").slice(0, MOST_SAID);
}

// Where the first of `words` from `from` on that's none of LEADS stands.
function pastLeads(words, from) {
    let at = from;
    while (at < words.length && LEADS.includes(String(words[at]).toLowerCase())) {
        at += 1;
    }
    return at;
}

// Where his words put a place right after the thing they start, at `thing`
// of `words`: `{ word, by }`, the word standing there and the word that put
// it, "" for none. With none it's the very next word. Past a word that puts
// one it's the first that isn't whose it is or what he calls it (LEADS),
// or the //path that word leads to the same way: "in the world zone
// //areas/reef" puts the zone, not the repository it's in.
function putAfter(words, thing) {
    const lead = String(words[thing + 1] ?? "").toLowerCase();
    const by = PUTS.includes(lead) ? lead : "";
    if (by === "") {
        return { word: String(words[thing + 1] ?? ""), by };
    }
    const at = pastLeads(words, thing + 2);
    const word = String(words[at] ?? "");
    const next = String(words[pastLeads(words, at + 1)] ?? "");
    return { word: zoneIn(word) === "" && zoneIn(next) !== "" ? next : word, by };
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
// Those that end alike are found first and only they are told apart, since
// telling each of 4000 names from every other at each letter of a path he
// types held the line (a council, 2026-12-10).
function nearOf(zone, known) {
    const end = lastStep(zone);
    const alike = known.filter(one => lastStep(one) === end);
    return alike.every(one => one === alike[0]) ? alike[0] ?? "" : "";
}
