// How the launcher's foot fits how things stand into the room it has.
// Each fact (the time, the date, the battery, the network, the volume, the
// day's AI spend, the agents) reads first as it glances, then as the least
// that tells Joel something; short of room still, the facts shrink to
// their glyph alone by collapse rank, lowest first, so each still shows
// it's there. A glyph never gives way: the marks have first claim on the
// foot, and what else is there makes room for them (Joel, 2026-10-28: "i
// want icons to be able to be there as much as possible"). A fact with
// no glyph, the date, gives way where it would have shrunk, and one with
// no rank, the time, never does. Apart from the
// launcher, so tests/answers.qml can hold it in Qt's own engine.
.pragma library

// The ways a fact reads, longest first.
const GLANCE = "glance";
const LEAST = "least";
const GLYPH = "glyph";
// What toldCut takes off a text before it cuts it again, the ellipsis an
// earlier cut left, and what it never leaves a cut ending in.
const CUT_BEFORE = /\u2026$/u;
const CUT_LEAVES = /[\s\u00b7,;:]+$/u;
// Where toldCut ends a text a word sooner: its last space, plain or the
// no-break one a hold taken back is said with (Becoming.told), which is
// no word's end to a split at plain spaces.
const CUT_AT = /[ \u00a0](?=[^ \u00a0]*$)/u;
// What parts a text into the words toldCut counts: a space of either kind.
const WORD_ENDS = /[ \u00a0]/u;
// A key is its mark and its word; an entry of a tell bears a colour after.
const KEY_BEARS = 2;

// Each fact as it reads its own way: a glyph that the fact before wears
// too is drawn once, and a fact left saying nothing is left out.
function told(facts) {
    return facts
        .map((fact, index) => {
            const shared = index > 0 && fact.sign !== "" && facts[index - 1].sign === fact.sign;
            const words = fact.way === GLYPH ? "" : fact[fact.way];
            const said = [shared ? "" : fact.sign, words].filter((part) => part !== "").join(" ");
            return Object.assign({}, fact, { said });
        })
        .filter((fact) => fact.said !== "");
}

function reading(facts, way) {
    return facts.map((fact) => Object.assign({}, fact, { way }));
}

function rankOf(fact) {
    return fact.entry.collapse ?? null;
}

// The collapse ranks the facts have, each once, lowest first.
function ranks(facts) {
    return facts
        .map(rankOf)
        .filter((rank, at, all) => rank !== null && all.indexOf(rank) === at)
        .sort((a, b) => a - b);
}

// Each way the facts can read, longest first: at a glance, then the
// least, then with each rank shrunk to its glyph, the last of which is
// the floor.
function stages(facts) {
    const order = ranks(facts);
    const out = [told(reading(facts, GLANCE))];
    let left = reading(facts, LEAST);
    for (const rank of order) {
        out.push(told(left));
        left = left
            .filter((fact) => rankOf(fact) !== rank || fact.sign !== "")
            .map((fact) => (rankOf(fact) === rank ? Object.assign({}, fact, { way: GLYPH }) : fact));
    }
    out.push(told(left));
    return out;
}

// The facts as the foot draws them, and which way they read, from the
// `from`th way on: the first that `fits` the room, or the shortest. The
// launcher starts each from the shortest it has had to read since it
// opened, so a fact growing by a digit flips every fact to its shortest
// once, and back never while it's open: "3 working" becoming "12
// working" and back moved the whole foot twice.
function fittedFrom(facts, fits, from) {
    const all = stages(facts);
    const start = Math.min(Math.max(0, from), all.length - 1);
    for (let stage = start; stage < all.length; stage += 1) {
        if (fits(all[stage])) {
            return { told: all[stage], stage };
        }
    }
    return { told: all[all.length - 1], stage: all.length - 1 };
}

// The keys the foot draws in the room the facts leave them, as `wide`
// measures them, Return first and drawn last: short of room, the
// key drawn furthest from Return gives way first, as Ctrl+] in does
// (VKCF3Z, 2026-11-05), and never Return nor the key just before it,
// Space ?, the way to every key. Drawn whatever their room, visual's keys
// ran over "1 new" and "2 chosen" on a full list at 2. Where keys are
// drawn so nothing slides and give way by need, as on the find, the words
// `yielding` names go first, in its order, wherever they're drawn, and
// the rest as above (VKCF3Z, 2026-11-06: the completion, then next time,
// and Ctrl+] in never).
function keysFitted(keys, wide, room, yielding = []) {
    let kept = keys;
    while (kept.length > 2 && wide(kept) > room) {
        const after = kept.slice(1);
        const word = yielding.find(one => after.some(key => key[1] === one));
        const going = word === undefined ? 1 : kept.findIndex((key, at) => at > 0 && key[1] === word);
        kept = kept.filter((_, at) => at !== going);
    }
    return kept;
}

// Where a key says its ending lasts: fifth, past the key, its word and
// their two colours, which are all KeyHints.qml draws of one. Third,
// where a key's colour stands, the mark was taken for one, and For You's
// d was drawn in no colour at all, all but black on the card
// (2026-12-07).
const LASTS = 4;

// d's key for a row's ending as the foot holds it, a key and its word,
// marked (LASTS) where the ending says it lasts (Words.ending), so what
// gives way (restYielding) reads that from the key itself and never
// finds the ending a second time to match it by its word. Its colours
// are left unsaid, so it is drawn as any key is.
function endingKey(key, word, ending) {
    return ending?.lasts === true ? [key, word, undefined, undefined, true] : [key, word];
}

// Normal's words that give way first on a row at rest, short of room, in
// order of need rather than as drawn: Tab's `into`, then the words of
// d's and y's `keys`, which Space ? lists, so - up and the colon outlast
// them (VKCF3Z, 2026-11-08). A d marked as lasting (endingKey) gives way
// after the colon's, `commands`, and still before - up, the one way back
// out of a step: the ending a row stands in For You to be given, the one
// act beside Return it is there for. In a look taken at 1440 by 900 For
// You's foot read "- up \u00b7 : commands \u00b7 Space ? keys \u00b7
// \u21b5 open" and never named the d that takes a row out (2026-12-07),
// a day after Joel called its rows "not removable". So at one narrow
// room such a row keeps - up where another keeps the colon, which is
// meant: the colon is typed from anywhere and Space ? lists it.
function restYielding(into, keys, commands) {
    const lasts = key => key[LASTS] === true;
    const words = held => held.map(key => key[1]);
    const first = [into].concat(words(keys.filter(key => !lasts(key))));
    const lasting = words(keys.filter(lasts));
    const order = lasting.length === 0 ? first : first.concat([commands], lasting);
    return order.filter(word => !!word);
}

// A tell still wider than `room` once what it can drop has given way
// (keysFitted keeps two): its name is cut at a whole word behind an
// ellipsis, then its words likewise, each no shorter than its first word,
// so what's said never runs over the facts or past the card. A refusal by
// a long session's name did, "not opened · it runs in a terminal the
// launcher can't reach" being most of the foot by itself (WCJQSG's ruling
// [d769b455]; docs/design.md: a long name ends in an ellipsis, and a cut
// falls at a whole word). Only a tell is cut, never a key's mark or word.
// A tell may run over entries, each bearing a colour as no key does: the
// first entry's two texts give way, then the words of each entry after
// it up to the first key; the mark such an entry opens with is never
// cut.
//
// A hold taken back is two such entries, its why alone and then what
// wasn't done beside its mark (Becoming.told), and gives way by a rule
// of its own (B3QV1X [d8d50761]): the why is what he doesn't know, and
// what wasn't done is what he pressed a moment ago. So what wasn't done
// goes first, to its opening words, which name the thing; then the why
// a word at a time; a why left too few words to say anything goes
// whole, since one word and a mark reads as broken; and only then the
// thing's name. Its why was one word to a cut at plain spaces, and what
// wasn't done was never looked at, so neither gave way at any width.
const NAMED_IN = 2;
const WHY_SAYS = 3;
function toldCut(said, wide, room) {
    if (said.length === 0 || wide(said) <= room) {
        return said;
    }
    const shorter = text => {
        const whole = text.replace(CUT_BEFORE, "");
        const at = whole.search(CUT_AT);
        const cut = at < 0 ? "" : whole.slice(0, at).replace(CUT_LEAVES, "");
        return cut === "" ? text : `${cut}\u2026`;
    };
    const key = said.findIndex((one, at) => at > 0 && one.length <= KEY_BEARS);
    const tells = key < 0 ? said.length : key;
    const made = said.map((one, at) => (at < tells ? one.slice() : one));
    const words = text => text.replace(CUT_BEFORE, "").split(WORD_ENDS).length;
    // Cuts one text a word at a time while the tell is too wide, to no
    // fewer words than `least`.
    const cut = (entry, at, least) => {
        let next = shorter(String(made[entry][at]));
        while (wide(made) > room && next !== made[entry][at] && words(next) >= least) {
            made[entry][at] = next;
            next = shorter(next);
        }
    };
    if (tells === 2 && made[0][1] === "") {
        cut(1, 1, NAMED_IN);
        cut(0, 0, WHY_SAYS);
        if (wide(made) > room) {
            made[0][0] = "";
        }
        cut(1, 1, 1);
        return made;
    }
    for (const [entry, at] of [[0, 0]].concat(made.slice(0, tells).map((_, to) => [to, 1]))) {
        cut(entry, at, 1);
    }
    return made;
}

// Whether the selected row's d and y need telling the foot anew: all it
// reads them for runs again each time they're told, and a step reads them
// as it selects its first row and again as its rows arrive, though most
// rows have neither (2026-11-10). `last` is what was last told, its row
// and its keys, each a key and its word. With none before and none now,
// nothing the foot says changes, whichever row they're for.
function toldAnew(last, row, keys) {
    if (last.keys.length === 0 && keys.length === 0) {
        return false;
    }
    return last.row !== row || JSON.stringify(last.keys) !== JSON.stringify(keys);
}

// The facts as the foot draws them, each with what it `said`, given
// whether facts so told `fit` the room.
function fitted(facts, fits) {
    return fittedFrom(facts, fits, 0).told;
}
