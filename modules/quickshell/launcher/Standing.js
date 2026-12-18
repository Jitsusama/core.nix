// How the launcher's foot fits how things stand into the room it has.
// Each fact (the time, the date, the battery, the network, the volume, the
// day's AI spend, the agents) reads first as it glances, then as the least
// that tells Joel something; short of room still, the facts shrink to
// their glyph alone by collapse rank, lowest first, so each still shows
// it's there. A glyph gives way to nothing but an entry's three keys:
// the marks have first claim on the foot, and what else is there makes
// room for them (Joel, 2026-10-28: "i want icons to be able to be there
// as much as possible"). A fact with no glyph, the date, gives way where
// it would have shrunk, and one with no rank, the time, stays as the
// marks do. The one exception is an entry of For You, whose Return, dd
// and ss say what becomes of it: where those three still lack room
// beside every mark, the marks give way to them, lowest rank first and
// the time last (yielded, entryFitted; O3RDTN's ruling of 2026-12-18).
// Apart from the launcher, so tests/answers.qml can hold it in Qt's own
// engine.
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

// The facts `left` with those of `rank` shrunk to their glyph, one with
// none gone.
function shrunk(left, rank) {
    return left
        .filter((fact) => rankOf(fact) !== rank || fact.sign !== "")
        .map((fact) => (rankOf(fact) === rank ? Object.assign({}, fact, { way: GLYPH }) : fact));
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
        left = shrunk(left, rank);
    }
    out.push(told(left));
    return out;
}

// What the facts read as past their floor, where marks give way to an
// entry's three keys: each rank's mark gone in turn, lowest first, then
// the time and whatever else has no rank, so the last is nothing at
// all. A rank whose going changes nothing drawn, as the date's, gone
// already, or the spend's while the agents wear its robot, is no way of
// its own.
function yielded(facts) {
    const order = ranks(facts);
    const said = drawn => drawn.map(fact => fact.said).join("\u241f");
    let left = order.reduce((shorter, rank) => shrunk(shorter, rank), reading(facts, LEAST));
    let last = told(left);
    const out = [];
    for (const rank of order) {
        left = left.filter(fact => rankOf(fact) !== rank);
        const next = told(left);
        if (said(next) !== said(last)) {
            out.push(next);
            last = next;
        }
    }
    return last.length === 0 ? out : out.concat([[]]);
}

// The facts as the foot draws them, and which way they read, from the
// `from`th way on: the first that `fits` the room, or the shortest. The
// launcher starts each from the shortest it has had to read since it
// opened, so a fact growing by a digit flips every fact to its shortest
// once, and back never while it's open: "3 working" becoming "12
// working" and back moved the whole foot twice.
//
// `yields` says the marks' giving way (yielded): how many of those ways
// have `gone` since the launcher opened, which stay gone as a shorter
// reading does, and whether more `may` now, as on an entry of For You
// alone. The answer's `gone` is how many have. Counted apart from the
// way read, since the facts' ranks come and go while it's open, and a
// way kept as one number would then name a mark gone that never went.
function fittedFrom(facts, fits, from, yields = { gone: 0, may: false }) {
    const all = stages(facts);
    const floor = all.length - 1;
    const start = Math.min(Math.max(0, from), floor);
    const past = yielded(facts);
    const gone = Math.min(Math.max(0, yields.gone), past.length);
    for (let stage = start; gone === 0 && stage <= floor; stage += 1) {
        if (fits(all[stage])) {
            return { told: all[stage], stage, gone };
        }
    }
    if (!yields.may || past.length === 0) {
        return { told: gone === 0 ? all[floor] : past[gone - 1], stage: floor, gone };
    }
    for (let went = Math.max(gone, 1); went < past.length; went += 1) {
        if (fits(past[went - 1])) {
            return { told: past[went - 1], stage: floor, gone: went };
        }
    }
    return { told: past[past.length - 1], stage: floor, gone: past.length };
}

// The keys the foot draws in the room the facts leave them, as `wide`
// measures them, Return first and drawn last: short of room, the
// key drawn furthest from Return gives way first, as Ctrl+] in does
// (VKCF3Z, 2026-11-05), and never Return nor the key just before it,
// Space ?, the way to every key, but on an entry of For You, where
// Space ? goes before its d and s do (entryFitted). Drawn whatever their room, visual's keys
// ran over "1 new" and "2 chosen" on a full list at 2. Where keys are
// drawn so nothing slides and give way by need, as on the find, the words
// `yielding` names go first, in its order, wherever they're drawn, and
// the rest as above (VKCF3Z, 2026-11-06: the completion, then next time,
// and Ctrl+] in never). It names a key by its word, or by the key
// itself (drawnAt), as a row's own keys are.
function keysFitted(keys, wide, room, yielding = []) {
    if (keys.length <= 2 || wide(keys) <= room) {
        return keys;
    }
    const going = yielding.map(one => drawnAt(keys, one)).find(place => place > 0) ?? 1;
    return keysFitted(keys.filter((_, at) => at !== going), wide, room, yielding);
}

// An entry of For You's keys in the foot: as keysFitted fits them in
// `rooms.room`, the room every mark and the time leave, while that keeps
// Return, its d that lasts and its save. Where it would drop one of the
// three, they alone are fitted in `rooms.most`, the room with no fact
// drawn, the save going before the d where even that lacks: the marks
// give way to the three keys that say what becomes of the entry, and
// to no other, so no key beside them is drawn in the room a mark gave.
function entryFitted(keys, wide, rooms, yielding) {
    const beside = keysFitted(keys, wide, rooms.room, yielding);
    const three = keys.filter((key, at) => at === 0 || key[LASTS] === true
        || key[SAVES] === true);
    return three.every(key => beside.includes(key)) ? beside
        : keysFitted(three, wide, rooms.most, yielding);
}

// Where among `keys`, past the first, the one that `one` of what gives
// way names is drawn, or -1: a word names the first key saying it, and
// a key the one with its letters and its word, since two keys of one
// row may say one word, as an ask's "dd later" and "ss later" do, and
// the word alone took whichever was drawn first.
function drawnAt(keys, one) {
    const names = Array.isArray(one)
        ? key => key[0] === one[0] && key[1] === one[1] : key => key[1] === one;
    return keys.findIndex((key, at) => at > 0 && names(key));
}

// An operator's key as it is pressed on one row, doubled, as the foot
// says it at rest ("dd close", "yy copy"): the key named is the key that
// does it, where the letter alone only begins it. And `pairs`, a foot's
// keys with what each does, with every operator of `operators` so
// doubled said once, as visual takes its rows on one press.
function pressed(key) {
    return key + key;
}

function pressedOnce(pairs, operators) {
    const doubled = Object.keys(operators).map(pressed);
    return pairs.map(pair => doubled.includes(pair[0]) ? [pair[0][0]].concat(pair.slice(1)) : pair);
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

// Where a key says it saves its row for later: sixth, past the mark of
// an ending that lasts, and as clear of the key's colours.
const SAVES = 5;

// s's key for a row's save as the foot holds it, a key and its word,
// marked (SAVES) so what gives way (restYielding) reads from the key
// itself that it is the save. Its colours are left unsaid, as d's are.
function savingKey(key, word) {
    return [key, word, undefined, undefined, undefined, true];
}

// What gives way first on a row at rest in normal, short of room, in
// order of need rather than as drawn: Tab's word, `into`, then the row's
// own `keys`, d's and y's, each named by the key itself, which Space ?
// lists, so - up and the colon outlast them (VKCF3Z, 2026-11-08). A d
// marked as lasting (endingKey) gives way after the colon's word,
// `commands`, and still before - up, the one way back out of a step:
// the ending a row stands in For You to be given, the one act beside
// Return it is there for. In a look taken at 1440 by 900 For
// You's foot read "- up \u00b7 : commands \u00b7 Space ? keys \u00b7
// \u21b5 open" and never named the d that takes a row out (2026-12-07),
// a day after Joel called its rows "not removable". So at one narrow
// room such a row keeps - up where another keeps the colon, which is
// meant: the colon is typed from anywhere and Space ? lists it. A save
// (savingKey) outlasts the colon as well and gives way just before
// such a d, ss being the one way to save an entry for later
// (2026-12-18, Joel: "no indication of something for later"). Off an
// entry of For You, where a foot has no room for it beside - up and
// that d, Space ? names it.
//
// On an entry of For You, `entry` naming the words of - up and Space ?
// (`up`, `keys`), those two give way as well, after the colon and
// before the save and the d: a thing is read only by a key whose foot
// said it would be, so what stays as room runs out is Return, then dd,
// then ss, then Space ?, and every other key goes before any of them
// (O3RDTN's ruling of 2026-12-18, on a look's foot that named no ss at
// 1.5 and no dd at 2). - up is still the last of the others to go.
function restYielding(into, keys, commands, entry = null) {
    const saves = keys.filter(key => key[SAVES] === true);
    const outlasting = saves.concat(keys.filter(key => key[LASTS] === true));
    const first = [into].concat(keys.filter(key => !outlasting.includes(key)));
    const others = entry === null ? [commands] : [commands, entry.up, entry.keys];
    const order = outlasting.length === 0 && entry === null ? first
        : first.concat(others, outlasting);
    return order.filter(one => !!one);
}

// A tell still wider than `room` once what it can drop has given way
// (keysFitted keeps two): its name is cut at a whole word behind an
// ellipsis, then its words likewise, each no shorter than its first word,
// so what's said never runs over the facts or past the card. A refusal by
// a long session's name did, "not opened · it runs in a terminal the
// launcher can't reach" being most of the foot by itself (WCJQSG's ruling
// [d769b455]; docs/design.md: a long name ends in an ellipsis, and a cut
// falls at a whole word). Only a tell is cut, never a key's mark or word.
//
// A tell made of a why and then what was or wasn't done beside its mark
// (Becoming.told) gives way by a rule of its own. Where what wasn't done
// opens with the thing's name (its entry says in how many words, NAMES),
// he pressed it a moment ago and the why is what he doesn't know (B3QV1X
// [d8d50761]): so what wasn't done goes first, to its name, and then the
// why a word at a time. A why left too few words to say anything goes
// whole, its entry with it, since one word beside a mark reads as broken
// and an empty entry still draws its dot; what was or wasn't done is
// then said from its whole again, in the room the why left, and cut to
// its name and at the last through it. Where it names nothing, as a
// link that found no place says, only the why's part differs: nothing
// goes before it. Such a tell's why was one word to a cut at plain
// spaces, and its second entry was never looked at, so it gave way at
// no width.
const NAMES = 5;
const WHY_SAYS = 3;
function toldCut(said, wide, room) {
    if (said.length === 0 || wide(said) <= room) {
        return said;
    }
    const shorter = text => {
        const whole = text.replace(CUT_BEFORE, "");
        const at = whole.search(CUT_AT);
        const stem = at < 0 ? "" : whole.slice(0, at).replace(CUT_LEAVES, "");
        return stem === "" ? text : `${stem}\u2026`;
    };
    const counted = text => text.replace(CUT_BEFORE, "").split(WORD_ENDS).length;
    // Cuts one text of a tell a word at a time while the tell is too
    // wide, to no fewer words than `least`.
    const cut = (tell, entry, text, least) => {
        let next = shorter(String(tell[entry][text]));
        while (wide(tell) > room && next !== tell[entry][text] && counted(next) >= least) {
            tell[entry][text] = next;
            next = shorter(next);
        }
    };
    const held = said.length > 1 && said[0].length > KEY_BEARS && said[0][1] === ""
        && said[1].length > KEY_BEARS;
    if (!held) {
        const made = [said[0].slice()].concat(said.slice(1));
        cut(made, 0, 0, 1);
        cut(made, 0, 1, 1);
        return made;
    }
    const named = Math.max(0, Number(said[1][NAMES] ?? 0));
    const made = [said[0].slice(), said[1].slice()].concat(said.slice(2));
    if (named > 0) {
        cut(made, 1, 1, named);
    }
    cut(made, 0, 0, WHY_SAYS);
    if (wide(made) <= room) {
        return made;
    }
    const left = [said[1].slice()].concat(said.slice(2));
    cut(left, 0, 1, Math.max(named, 1));
    cut(left, 0, 1, 1);
    return left;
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
