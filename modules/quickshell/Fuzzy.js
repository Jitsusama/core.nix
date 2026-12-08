.pragma library
// Matching by words: each word typed has to be the start of a word in the
// item, its letters unbroken, so what's found is what was typed and
// nothing that merely holds its letters scattered about. Joel asked for it
// (2026-10-23): scattered matches filled the list with things he had to
// read to rule out. "vol up" finds "Turn the volume up", "chro" finds
// "Google Chrome", "pass" finds "1Password", and "gc" finds nothing.
//
// - Words match on their own, in any order, so "open term" finds "Open a
//   terminal".
// - A word starts where fzf says one does: after a space, a delimiter or
//   other punctuation, at a capital after a small letter or a digit, and
//   at a digit after a letter.
// - Matches rank by fzf's constants, so a word landing at the start of the
//   item, or on a stronger boundary, ranks first.
// - An item is prepared once, when it appears, so a query only compares
//   character codes and reads bonuses it already has.
//
// It runs on every key, in Qt's JavaScript engine, so a miss allocates
// nothing and a hit only its answer.

const scoreMatch = 16;
const gapStart = -3;
const gapExtension = -1;
const bonusBoundary = scoreMatch / 2;
const bonusNonWord = scoreMatch / 2;
const bonusCamel = bonusBoundary + gapExtension;
const bonusConsecutive = -(gapStart + gapExtension);
const bonusFirstLetter = 2;
const bonusBoundaryWhite = bonusBoundary + 2;
const bonusBoundaryDelimiter = bonusBoundary + 1;
// Ours, not fzf's: a word typed whole beats one it only begins, so "pi"
// finds pi before a picture.
const bonusWhole = bonusBoundary;

// The kinds of character a bonus depends on, in fzf's order: anything
// past nonWord is part of a word.
const white = 0;
const nonWord = 1;
const delimiter = 2;
const lower = 3;
const upper = 4;
const letter = 5;
const number = 6;

const delimiters = "/,:;|";

// Whether a character past ASCII is a mark rather than a letter: General
// Punctuation's dashes, quotes, bullets and the like (U+2010 to U+2027
// and U+2030 to U+205E, which leaves out its spaces and its unseen
// characters, the joiner of emoji among them), and Latin-1's inverted
// marks, section and paragraph signs, middle dot and angled quotes. With
// no case each was taken for a letter, so the word after one started
// nothing: "quar" didn't find a Quarterly in curled quotes, nor "draft"
// the draft after a long dash. The daemons' matcher names the same
// (modules/ready-rows/src/fuzzy.rs).
function marks(code) {
    return (code >= 0x2010 && code <= 0x2027) || (code >= 0x2030 && code <= 0x205e)
        || code === 0xa1 || code === 0xa7 || code === 0xab || code === 0xb6 || code === 0xb7
        || code === 0xbb || code === 0xbf;
}

function kindOf(c) {
    if (c === " " || c === "\t" || c === "\n") return white;
    if (c >= "0" && c <= "9") return number;
    if (c >= "a" && c <= "z") return lower;
    if (c >= "A" && c <= "Z") return upper;
    if (delimiters.includes(c)) return delimiter;
    if (c.charCodeAt(0) < 128 || marks(c.charCodeAt(0))) return nonWord;
    if (c.toLowerCase() !== c) return upper;
    if (c.toUpperCase() !== c) return lower;
    return /\s/.test(c) ? white : letter;
}

// What landing on a character is worth, given the one before it. A
// capital after a digit counts as a new word too, so the P of
// "1Password" is a start.
function bonusFor(before, kind) {
    if (kind > nonWord) {
        if (before === white) return bonusBoundaryWhite;
        if (before === delimiter) return bonusBoundaryDelimiter;
        if (before === nonWord) return bonusBoundary;
    }
    if (before === lower && kind === upper) return bonusCamel;
    if (before === number && kind === upper) return bonusCamel;
    if (before !== number && kind === number) return bonusCamel;
    if (kind === nonWord || kind === delimiter) return bonusNonWord;
    if (kind === white) return bonusBoundaryWhite;
    return 0;
}

// Which letters a text holds, one bit each for a to z and one for any
// digit, so an item missing a letter of the query is passed over with one
// test and no call. Anything else shares the last bit. A caller looping
// over many items tests (item.mask & letters(words)) itself before calling
// match, since in Qt's engine the call costs more than the test.
function bitOf(code) {
    if (code >= 97 && code <= 122) return 1 << (code - 97);
    if (code >= 48 && code <= 57) return 1 << 26;
    return 1 << 27;
}

function letters(ws) {
    let mask = 0;
    for (const w of ws)
        for (let i = 0; i < w.length; i++) mask |= bitOf(w.charCodeAt(i));
    return mask;
}

// The letters a text's words start with, as `letters` says letters: where
// a word typed may begin to match (align), so one whose first letter isn't
// among them can't, and is passed over before anything is made ready. Its
// closed-up form starts words only where the text does, so it's the same.
function starts(text) {
    const source = String(text);
    let mask = 0;
    let before = white;
    for (let j = 0; j < source.length; j++) {
        const c = source[j];
        const kind = kindOf(c);
        if (bonusFor(before, kind) > 0) {
            const l = c.toLowerCase();
            mask |= bitOf((l.length === 1 ? l : c).charCodeAt(0));
        }
        before = kind;
    }
    return mask;
}

// Whether each word typed starts with a letter some word of the text does.
function begins(mask, ws) {
    for (const w of ws)
        if ((mask & bitOf(w.charCodeAt(0))) === 0) return false;
    return true;
}

// A letter or a digit, either side of a hyphen that joins a word.
const JOINED = /[a-z0-9\u00c0-\u024f]/i;
const HYPHEN = 45;
const APOSTROPHE = 39;

// A hyphen or an apostrophe past ASCII, read as the one a keyboard
// types: U+2010, Unicode's own hyphen, U+2011, the one that never breaks
// a line, which is how a page writes Wi-Fi, and U+2019, the curled
// apostrophe a writing tool makes of the straight one. Each is ASCII's
// in a text made ready and in the words typed, so "wifi" and "wi-fi"
// find a Wi-Fi written with either hyphen and "what's" a What's written
// curled, where each was a mark of its own, the word after it found and
// the word across it missed. One for one, so the letters' places stand.
// The daemons' matcher reads the same (modules/ready-rows/src/fuzzy.rs).
// twinOf alone says which ASCII one each is, so the list is kept once.
const ALIKE = /[\u2010\u2011\u2019]/g;
function twinOf(code) {
    if (code === 0x2010 || code === 0x2011) return HYPHEN;
    return code === 0x2019 ? APOSTROPHE : 0;
}
function twinned(text) {
    return text.replace(ALIKE, one => String.fromCharCode(twinOf(one.charCodeAt(0))));
}

// A word of a text made ready, as its text writes it: each hyphen or
// apostrophe past ASCII put back where the word, read at `at`, has
// ASCII's. The word shown after a row's name is drawn so, or a row's own
// "what's", written curled, would be shown with a typewriter's.
function untwinned(item, at, word) {
    return word.replace(/['-]/g, (one, i) =>
        twinOf(item.text.charCodeAt(at + i)) > 0 ? item.text[at + i] : one);
}

// What kindOf and lower case say of each ASCII character, worked out once,
// so making a text ready makes no string for each of its letters. Those,
// and the folded text grown a letter at a time, which the engine keeps as
// a chain of every piece it grew from, were most of what making a text
// ready allocated: 20,000 texts peaked the engine's heap at 263 MB, against
// 65 MB without them (Qt 6.11, QV4_MM_STATS).
const ASCII = 128;
const asciiKinds = new Int8Array(ASCII);
const asciiLower = new Uint16Array(ASCII);
for (let code = 0; code < ASCII; code++) {
    asciiKinds[code] = kindOf(String.fromCharCode(code));
    asciiLower[code] = lowerOf(String.fromCharCode(code));
}

// A character's code in lower case, where lower case is one character.
function lowerOf(c) {
    const l = c.toLowerCase();
    return (l.length === 1 ? l : c).charCodeAt(0);
}

// Character codes as one string, made at once rather than a letter at a
// time, in pieces short enough to pass as a call's arguments.
const PIECE = 4096;
function textOf(codes) {
    let text = "";
    for (let at = 0; at < codes.length; at += PIECE)
        text += String.fromCharCode(...codes.slice(at, at + PIECE));
    return text;
}

// An item ready to be matched: its text, its letters in lower case (one
// for one, so positions line up), each letter's bonus, and which letters
// it holds. A word written with a hyphen is the same word typed without
// one, so "wifi" is Wi-Fi: it's kept closed up too, with where each of its
// letters is in the text. The lower case is the engine's own for the whole
// text wherever that is one for one, which is every text but one holding a
// letter whose lower case is two, as İ's is; only then is it made from the
// codes, since spreading them into a call makes a value for each
// (QV4::Runtime::CallWithSpread): that was the most any of the shell's
// JavaScript allocated, 66 MB in its first four minutes (2026-11-04).
function prepare(text) {
    const source = String(text);
    const n = source.length;
    const bonus = new Int8Array(n);
    const codes = new Uint16Array(n);
    let mask = 0;
    let first = 0;
    let before = white;
    let alike = false;
    for (let j = 0; j < n; j++) {
        const code = source.charCodeAt(j);
        const kind = code < ASCII ? asciiKinds[code] : kindOf(source[j]);
        bonus[j] = bonusFor(before, kind);
        before = kind;
        if (code < ASCII) {
            codes[j] = asciiLower[code];
        } else {
            const twin = twinOf(code);
            alike = alike || twin > 0;
            codes[j] = twin || lowerOf(source[j]);
        }
        mask |= bitOf(codes[j]);
        if (bonus[j] > 0) first |= bitOf(codes[j]);
    }
    const lower = source.toLowerCase();
    const folded = lower.length !== n ? textOf(codes) : alike ? twinned(lower) : lower;
    return Object.assign({ text: source, folded: folded, bonus: bonus, mask: mask,
        starts: first }, closedUp(source, folded, bonus));
}

// Texts already made ready, by their text, so a row made again as its list
// changes, as Quests' are whenever a quest is written, finds its name ready
// rather than making it again on the next key. Kept to the most a desktop
// shows and its people's names and emails, in two lots: past that, the lot
// before is forgotten, and what's still asked for is carried into the new
// one. Forgetting everything at once has every collection make everything
// ready again on the same key; Joel's slowest keys are ones where Quests,
// Notices and People were all slow together, up to 2 s (launcher-trials.json,
// 2026-10-26 to 30). Each lot is an object by text rather than a Map: Qt's
// engine finds a Map's key by comparing it with every key it holds
// (qv4estable.cpp), 36 us a text in a full lot against 0.35 for an
// object's, whose names it hashes, for about 8 MB more (2026-10-30).
const KEPT = 20000;
let keptItems = Object.create(null);
let keptCount = 0;
let keptBefore = Object.create(null);
// How many texts have been made ready rather than found kept, so the
// launcher can tell a search that had to make some.
let keptMade = 0;

// The text made ready to match, once while it reads the same.
function kept(text) {
    const key = String(text);
    let item = keptItems[key];
    if (item === undefined) {
        if (keptCount >= KEPT) {
            keptBefore = keptItems;
            keptItems = Object.create(null);
            keptCount = 0;
        }
        item = keptBefore[key];
        if (item === undefined) {
            item = prepare(key);
            keptMade += 1;
        }
        keptItems[key] = item;
        keptCount += 1;
    }
    return item;
}

// How many texts kept() has made ready so far.
function keptSoFar() {
    return keptMade;
}

// The text with each hyphen inside a word taken out, its letters' places in
// the text, and their bonuses as the closed-up word has them, or nothing
// for a text without such a hyphen. Most texts have none, and are passed
// at once. The rest are counted first, so the places and bonuses are typed
// arrays of their size and the closed-up text is joined from the few
// pieces between hyphens: grown a place at a time, an array of numbers
// and a text spread from it kept a hyphenated text at 8 KB, four times one
// without (tests/fuzzy-light.qml, 2026-11-04).
function closedUp(source, folded, bonus) {
    if (folded.indexOf("-") < 0) return { closed: null };
    const n = source.length;
    const inside = j => folded.charCodeAt(j) === HYPHEN && j > 0 && j < n - 1
        && JOINED.test(source[j - 1]) && JOINED.test(source[j + 1]);
    let gone = 0;
    for (let j = 1; j < n - 1; j++)
        if (inside(j)) gone += 1;
    if (gone === 0) return { closed: null };
    const closedAt = new Int32Array(n - gone);
    const closedBonus = new Int8Array(n - gone);
    const pieces = [];
    let from = 0;
    let k = 0;
    for (let j = 0; j < n; j++) {
        if (inside(j)) {
            pieces.push(folded.slice(from, j));
            from = j + 1;
            continue;
        }
        closedAt[k] = j;
        closedBonus[k] = k > 0 && j !== closedAt[k - 1] + 1 ? 0 : bonus[j];
        k += 1;
    }
    pieces.push(folded.slice(from));
    return { closed: pieces.join(""), closedAt: closedAt, closedBonus: closedBonus };
}

// What a word is worth landing at `at`: fzf's score for a run of letters,
// the first worth more where a stronger word starts and doubled, each
// later one keeping the bonus of the start of its run, unless a stronger
// word start inside it begins a new one. A run ending where its word ends
// is worth more again, unless it's the end of a word an apostrophe broke,
// as the s of "what's" is.
function worth(bonus, at, m, whole) {
    let opened = bonus[at];
    let score = scoreMatch + opened * bonusFirstLetter;
    for (let j = at + 1; j < at + m; j++) {
        const b = bonus[j];
        if (b >= bonusBoundary && b > opened) {
            opened = b;
            score += scoreMatch + b;
        } else {
            score += scoreMatch + Math.max(b, bonusConsecutive, opened);
        }
    }
    if (whole && (at + m >= bonus.length || bonus[at + m] > 0)) score += bonusWhole;
    return score;
}

// Whether the letter at `at` follows an apostrophe inside a word, as the
// s of "what's" and the ll of "you'll" do: those letters are the word's
// own, so they're never a word typed whole, though they can still be
// found by, as "roll" finds "rock'n'roll". The text is an item's made
// ready, where a curled apostrophe is the straight one already.
function broken(text, at) {
    return text[at - 1] === "'" && at > 1 && kindOf(text[at - 2]) > delimiter;
}

// The best place one word of a query (already in lower case) starts a word
// in a prepared item: its score, or -1 if it starts none. Given an array,
// it puts where each letter landed into it.
function align(item, word, positions) {
    const text = item.folded;
    const bonus = item.bonus;
    const m = word.length;
    if (m === 0) return 0;
    let best = -1;
    let bestAt = -1;
    for (let at = text.indexOf(word); at >= 0; at = text.indexOf(word, at + 1)) {
        if (bonus[at] <= 0) continue;
        const score = worth(bonus, at, m, !broken(text, at));
        if (score > best) {
            best = score;
            bestAt = at;
        }
    }
    if (best < 0 && item.closed)
        return alignClosed(item, word, positions);
    if (positions && bestAt >= 0)
        for (let j = bestAt; j < bestAt + m; j++) positions.push(j);
    return best;
}

// As align, over the text closed up, for a word typed without the hyphen
// its text has: the letters it lands on are put where they are in the text.
function alignClosed(item, word, positions) {
    const text = item.closed;
    const bonus = item.closedBonus;
    const m = word.length;
    let best = -1;
    let bestAt = -1;
    for (let at = text.indexOf(word); at >= 0; at = text.indexOf(word, at + 1)) {
        if (bonus[at] <= 0) continue;
        const score = worth(bonus, at, m, !broken(text, at));
        if (score > best) {
            best = score;
            bestAt = at;
        }
    }
    if (positions && bestAt >= 0)
        for (let k = bestAt; k < bestAt + m; k++) positions.push(item.closedAt[k]);
    return best;
}

// What's typed as a question is read: in lower case, its spaces single,
// without a closing question mark.
function plainly(typed) {
    return String(typed).trim().toLowerCase().replace(/\s+/g, " ").replace(/\s*\?$/, "");
}

// The words of a query, in lower case, a hyphen or an apostrophe past
// ASCII as a keyboard's (twinOf), as a text made ready has them.
function words(query) {
    return twinned(String(query).toLowerCase()).split(/\s+/).filter(w => w.length > 0);
}

// The word that found a thing by what else it's called ("sleep" for
// Suspend the machine), shown after its name so he can see why it's there:
// the run of its other words that the words typed start, each of them one
// its name doesn't say, or the first of those, and "" when there's none.
// A name says a word that lands on it as the find lands one (align: at a
// word's start, written as it is or with its hyphens closed), or that is
// one of its own in the plural: "reviews" over "Review tern#12" told him
// nothing the name hadn't, on every row (WCJQSG, 2026-12-07). Only a
// name's word of three letters or more has a plural here, or "a" would
// say "as" and "it" "its", at the cost of "prs" shown over a PR; "-es"
// makes one only after a hiss ("boxes", never "notes" from Not now); and
// a word of the row's own that is its name's plural is the name's, so
// "boxe" on the way to "boxes" shows nothing, unless another of the row's
// words starts so ("boxed"). A plural that is another word ("news" over
// New window) is still taken as the name's. The row's other words are
// read the same way, so one found from inside ("wifi" in wi-fi, "gtk" in
// (GTK)) is said whole, as the row writes it. Only what a row can draw of
// a name is read, and a bounded run of its other words, so a title or an
// album another program wrote costs little more than ours; a word of a
// name past what's drawn is one the row doesn't say, and is said.
const NAME_READ = 200;
const WORDS_READ = 2000;
const HISS = /(?:[sxz]|[cs]h)$/;

// Where a word typed lands on a prepared text as align lands it, each
// place in the text; asked `whole`, only where it is a word to its end.
function landings(item, word, whole) {
    const found = [];
    const read = (text, bonus, placed) => {
        for (let at = text.indexOf(word); at >= 0; at = text.indexOf(word, at + 1)) {
            const end = at + word.length;
            if (bonus[at] > 0 && (!whole || end >= bonus.length || bonus[end] > 0))
                found.push(placed(at));
        }
    };
    read(item.folded, item.bonus, at => at);
    if (item.closed) read(item.closed, item.closedBonus, at => item.closedAt[at]);
    return found;
}

function saidAs(typed, name, keywords) {
    const title = prepare(String(name).slice(0, NAME_READ));
    // Its other words come ready from a row, which the find made so.
    const all = typeof keywords === "string" ? prepare(keywords.slice(0, WORDS_READ)) : keywords;
    const row = all.folded.length <= WORDS_READ ? all : Object.assign({}, all, {
        folded: all.folded.slice(0, WORDS_READ),
        closed: all.closed ? all.closed.slice(0, WORDS_READ) : null
    });
    const ends = (word, ending) => word.length >= 3 + ending.length && word.endsWith(ending)
        && landings(title, word.slice(0, -ending.length), true).length > 0;
    const named = word => landings(title, word, false).length > 0 || ends(word, "s")
        || (ends(word, "es") && HISS.test(word.slice(0, -2)));
    // The row's other words, each with where it starts among them.
    const own = [];
    const spaced = /\S+/g;
    for (let one = spaced.exec(row.folded); one; one = spaced.exec(row.folded))
        if (!named(one[0])) own.push({ word: one[0], at: one.index });
    // For each word typed that the name doesn't say, which of those it
    // lands in; one landing in none is passed over.
    const lands = words(typed).filter(word => !named(word)).map(word => {
        const places = landings(row, word, false);
        return own.map(one => places.some(at => at >= one.at && at < one.at + one.word.length));
    }).filter(inOwn => inOwn.includes(true));
    if (lands.length === 0)
        return "";
    const written = one => untwinned(row, one.at, one.word);
    for (let at = 0; at + lands.length <= own.length; at++) {
        if (lands.every((inOwn, i) => inOwn[at + i]))
            return own.slice(at, at + lands.length).map(written).join(" ");
    }
    return written(own[lands[0].indexOf(true)]);
}

// What match answers for an item that doesn't match, shared so a miss
// costs nothing.
const missed = Object.freeze({ score: -1, grade: 3 });

// How well a prepared item answers a query whose words may land in any
// order: the sum of each word's best landing, or -1 if any word starts
// none of its words. Its grade is 0, every word landed whole, which is the
// only way one matches now; callers that keep the tidiest of their matches
// still read it. With wantPositions, the letters to bring forward, in
// order.
function match(item, query, wantPositions) {
    const ws = Array.isArray(query) ? query : words(query);
    if (!wantPositions) {
        const need = letters(ws);
        if ((item.mask & need) !== need || !begins(item.starts, ws)) return missed;
    }
    let total = 0;
    const marks = wantPositions ? [] : null;
    for (let k = 0; k < ws.length; k++) {
        const score = align(item, ws[k], marks);
        if (score < 0) return missed;
        total += score;
    }
    if (!marks) return { score: total, grade: 0 };
    const positions = Array.from(new Set(marks)).sort((a, b) => a - b);
    return { score: total, grade: 0, positions: positions };
}

// The letters a match brought forward as runs, [start, end] each, the
// letters side by side run together: a wash lays one ground under each
// run (Wash.qml), so a word found reads as one find, as his Neovim's
// Search draws one, rather than as a ground a letter.
function runs(positions) {
    const out = [];
    for (const at of positions) {
        const last = out.length > 0 ? out[out.length - 1] : null;
        if (last !== null && last[1] === at)
            last[1] = at + 1;
        else
            out.push([at, at + 1]);
    }
    return out;
}

// Matches worth showing, best first: those as tidy as the tidiest, and a
// thing marked kept (one picked for this query before) whatever its grade.
// Ties go to the shorter text, then the alphabet. Each found thing is
// { item, score, grade } plus whatever the caller put on it.
function keep(found) {
    let finest = 3;
    for (const f of found) if (f.score >= 0 && f.grade < finest) finest = f.grade;
    return found
        .filter(f => f.score >= 0 && (f.grade <= finest || f.kept))
        .sort((a, b) => b.score - a.score || a.item.text.length - b.item.text.length
            || (a.item.text < b.item.text ? -1 : a.item.text > b.item.text ? 1 : 0));
}
