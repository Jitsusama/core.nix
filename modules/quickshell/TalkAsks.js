// Whether a line typed on Super+S's talk line that begins a start asks rather
// than tells (TalkStarts.js's begins): one that asks is the void's, since a
// question that starts a paid cell costs more than a task the void is asked
// to start, so where a line may ask, it asks. Where its marks stand is what
// is read, and of what its words mean only the two below that turn a colon
// (TURNS, SPELT). tests/talk-starts.qml holds it to its cases in Qt's own
// engine.
.pragma library
.import "TalkPuts.js" as Puts

// A mark that asks, wherever it stands in a word but against a plain letter
// or figure after it, where it is the word's own, as in a link's "?q=1": his
// keyboard's, and those a pasted line may bear, the wide and the small ones,
// the doubled ones, the Arabic one and the two drawn as pictures. Read only
// at a word's end, "start a cell or wait?(y/n)" started a paid cell (a
// council, 2026-12-10).
const ASKS = /[?\uff1f\ufe56\ufe16\u2047\u2048\u2049\u2753\u2754\u061f](?![A-Za-z0-9])/u;

// How many words after the thing a colon may stand on and still set what
// follows off as the task, as "now:" and "to review this:" do, and how many
// must follow the thing in all before one does: with so few, the line is
// only how it begins, and "start a cell now: gate red?" asks. Words of marks
// alone, a dash or a face, are none of them.
const AFTER = 3;

// The word that turns a line into a choice between starting and not: with
// one between the thing and a colon, that colon sets no task off, so "start
// a cell or wait: what do you think?" asks. And the word a colon only
// spells, "re:", which sets none off either. Each started a paid cell in a
// line of more than six words (a council, 2026-12-10).
const TURNS = ["or"];
const SPELT = ["re"];

// What rounds a word.
const ROUND = /^[^a-z0-9]+|[^a-z0-9]+$/gu;

// Whether a word as typed asks (ASKS): "cell?", "cell?!", "wait?(y/n)" and
// a mark standing alone.
function asking(typed) {
    return ASKS.test(String(typed ?? ""));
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
// rounds it, as TURNS and SPELT hold theirs.
function bare(word) {
    return String(word ?? "").replace(ROUND, "");
}

// How many of `words` are words, none of marks alone (TalkPuts.js's
// wordless): counted too, a dash or a face used up one of the AFTER words a
// colon may stand on.
function counted(words) {
    return words.filter(word => !Puts.wordless(word)).length;
}

// Where the word stands whose colon sets the task off in `said`, joined,
// whose thing to start is its word `at`: `said.length` where none does. A
// colon on the thing always does. One further on (TalkPuts.js's endsAt, the
// one rule a start's place is read by too) does where it stands on one of
// the AFTER words after the thing, more than AFTER words follow the thing,
// nothing between turns the line (TURNS) and the colon isn't its word's
// spelling (SPELT). Both counts are taken from the thing: taken from the
// line's first word, "please spin up a cloud cell now: gate red?" started a
// paid cell where "start a cell now: gate red?" asked (a council,
// 2026-12-10).
function taskAt(said, at) {
    const ends = Puts.endsAt(said, at);
    if (ends === at || ends === said.length) {
        return ends;
    }
    const led = said.slice(at + 1, ends + 1);
    const reaches = counted(led) <= AFTER && counted(said.slice(at + 1)) > AFTER;
    const turned = led.some(word => TURNS.includes(bare(word)))
        || SPELT.includes(bare(said[ends]));
    return reaches && !turned ? ends : said.length;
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
