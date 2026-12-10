// Whether a line typed on Super+S's talk line that begins a start asks rather
// than tells (TalkStarts.js's begins): one that asks is the void's, since a
// question that starts a paid cell costs more than a task the void is asked
// to start, so where a line may ask, it asks. Where its marks stand is what
// is read, and of what its words mean only the two below that turn a colon
// (TURNS, SPELT). tests/talk-starts.qml holds it to its cases in Qt's own
// engine.
.pragma library
.import "TalkPuts.js" as Puts

// A mark that asks, wherever it stands in a word: his keyboard's, and those
// a pasted line may bear, the wide and the small ones, the doubled ones,
// the one that stresses as it asks, the turned one, the Arabic and the
// Greek ones and the two drawn as pictures. Read only at a word's end,
// "start a cell or wait?(y/n)" started a paid cell, and so did a line
// ending in a mark the list lacked (councils, 2026-12-10).
const ASKS = /[?\uff1f\ufe56\ufe16\u2047\u2048\u2049\u2753\u2754\u061f\u203d\u2e2e\u037e]/u;

// Where a link begins in a word, and his own mark in one against a plain
// letter or figure after it, where it is the link's and asks nothing, as
// "?q=1" is. In any other word a mark against a letter asks: taken as the
// word's own there, a question with its space missed, "start a cell or
// not?i can't tell", started a paid cell. So does one before the link in
// its word, the same miss ahead of a pasted link, "or wait?https://...":
// excused wherever it stood in a word bearing a link, that one started a
// paid cell too (councils, 2026-12-10).
const LINK = /:\/\//u;
const QUERY = /\?(?=[A-Za-z0-9])/gu;

// How many words after the thing a colon may stand on and still set what
// follows off as the task, as "now:" and "to review this:" do, and how many
// must stand past it, up to and with the first that asks, before it does:
// with so few, what it sets off is the question and no task, and "start a
// cell now: gate red?" asks. Words of marks alone, a dash or a face, are
// none of them. Counted from the thing to the line's end, a word after the
// question made a start of it, "start a cell now: gate red? thanks", and a
// colon on the third word left one word to ask it, "start a cell for the
// gate: thoughts?" (a council, 2026-12-10).
const AFTER = 3;

// The word that turns a line into a choice between starting and not: with
// one between the thing and a colon, or first after it, that colon sets no
// task off, so "start a cell or wait: what do you think?" asks and "start
// a cell now: or should I wait?" does. And the words a colon only spells,
// "re:" and its like, which set none off either. Each started a paid cell
// (councils, 2026-12-10).
const TURNS = ["or"];
const SPELT = ["re", "wrt", "fyi", "ps", "nb"];

// What rounds a word, and the longest word read for it: none of TURNS or
// SPELT is near so long with what rounds it, and rounding a pasted run of
// marks a line long, at every letter typed, is the read TalkPuts.js's TAIL
// stops (a council, 2026-12-10).
const ROUND = /^[^a-z0-9]+|[^a-z0-9]+$/gu;
const LONGEST = 24;

// Whether a word as typed asks (ASKS): "cell?", "cell?!", "wait?(y/n)",
// "not?i" and a mark standing alone, never a link's own (QUERY), which
// stands after where the link begins (LINK).
function asking(typed) {
    const word = String(typed ?? "");
    const at = word.search(LINK);
    return ASKS.test(at < 0 ? word : word.slice(0, at) + word.slice(at).replace(QUERY, ""));
}

// His words `typed` with each mark standing alone that is the word before's
// (TalkPuts.js's lone: one that asks, with what stresses it, or a colon)
// joined to it, so "start a cell : mend it" sets its task off as "cell:"
// does. A dash, an arrow, an ampersand, a face and a word in another script
// are each a word of their own: joined by having no plain letter, ":)"
// became a colon on the word before it (a council, 2026-12-10).
function joined(typed) {
    const said = [];
    for (const word of typed) {
        if (said.length > 0 && Puts.lone(word)) {
            said[said.length - 1] += word;
        } else {
            said.push(word);
        }
    }
    return said;
}

// A word of his, in the small letters his words are read in, bare of what
// rounds it, as TURNS and SPELT hold theirs: "" for one too long to be any
// of them (LONGEST).
function bare(word) {
    const typed = String(word ?? "");
    return typed.length > LONGEST ? "" : typed.replace(ROUND, "");
}

// Whether a word of his turns the line into a choice (TURNS), alone or as
// a half of two joined by a stroke: "or", "(or", "and/or".
function turns(word) {
    return bare(word).split("/").some(half => TURNS.includes(half));
}

// Where the first word of `said` from `at` on stands that he typed a colon
// after (TalkPuts.js's endsAt, the one rule a start's place is read by
// too) which doesn't only spell its word (SPELT): `said.length` where none
// does. Weighed by the line's first colon alone, "start a session re: the
// gate: is it red?" went to the void for its "re:", past a colon that set
// its task off (a council, 2026-12-10).
function colonAt(said, at) {
    let ends = Puts.endsAt(said, at);
    while (ends < said.length && SPELT.includes(bare(said[ends]))) {
        ends = Puts.endsAt(said, ends + 1);
    }
    return ends;
}

// How many of `words` are words, none of marks alone (TalkPuts.js's
// wordless): counted too, a dash or a face used up one of the AFTER words a
// colon may stand on.
function counted(words) {
    return words.filter(word => !Puts.wordless(word)).length;
}

// The first word of `said` past its word `at` that is a word (counted), ""
// for none. Read as the very next, a dash, an ellipsis or a face typed
// after a colon hid the word that turns the line, and "start a cell: - or
// wait?" started a paid cell (a council, 2026-12-10).
function wordPast(said, at) {
    return said.find((word, here) => here > at && !Puts.wordless(word)) ?? "";
}

// Where the word stands whose colon sets the task off in `said`, joined,
// whose thing to start is its word `at`: `said.length` where none does. A
// colon on the thing does, whatever follows but a word that turns the line
// (TURNS), the first after it (wordPast). One further on (colonAt) does
// where it stands on one of the AFTER words after the thing, AFTER words
// or more stand past it up to and with the first that asks, and nothing
// between the thing and the word after the colon turns the line. The first count is taken from the
// thing: taken from the line's first word, "please spin up a cloud cell
// now: gate red?" started a paid cell where "start a cell now: gate red?"
// asked (a council, 2026-12-10).
function taskAt(said, at) {
    const ends = colonAt(said, at);
    if (ends === said.length || turns(wordPast(said, ends))) {
        return said.length;
    }
    if (ends === at) {
        return ends;
    }
    const led = said.slice(at + 1, ends + 1);
    const asked = said.findIndex((word, here) => here > ends && asking(word));
    const past = said.slice(ends + 1, asked < 0 ? said.length : asked + 1);
    const reaches = counted(led) <= AFTER && (asked < 0 || counted(past) >= AFTER);
    return reaches && !led.some(turns) ? ends : said.length;
}

// Whether a line whose thing to start is its word `at` asks rather than
// tells. It asks where any word of it bears a mark that asks, up to and
// with the word whose colon sets the task off (taskAt), the whole line
// where none does: what a colon sets off is the task, and a task that asks
// is still a start. Read on the thing, the three words after it and the
// last word alone, a face, a sign-off or a remark after the question hid
// it, and "start a cell or wait for the gate? :)" started a paid cell
// (councils, 2026-12-10). So a task typed as a question with no colon to
// set it off is the void's, however long.
function asks(typed, at) {
    const said = joined(typed);
    return said.slice(0, taskAt(said, at) + 1).some(asking);
}
