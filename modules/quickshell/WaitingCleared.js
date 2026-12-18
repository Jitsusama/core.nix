// Joel's clear on a to-do, for Waiting.js (the folder's), WaitingAfar.js
// (those said on other machines) and WaitingOnYou.qml: he will not do
// it, so it leaves every list and count of his and stands in History,
// and its owner is told cleared, never done (O3RDTN's design,
// 2026-12-18: "dd clears every entry that is not a session's ask").
// - The to-do daemon keeps the word and tells the owner (modules/to-do's
//   acts/clear.rs): the folder's in `cleared` in mission/settled.json,
//   by the to-do's key with what it asked then, and a far one's in a
//   file of the daemon's own, told here as its record's `state` and
//   `joel`. Nothing of it is kept by the shell.
// - A clear holds to what the to-do asks and to no raising: the same
//   asked anew stays cleared, and one that asks otherwise waits on him
//   again, saying what changed. A done of his that stands is his word
//   over it, and of a clear and a put-off the one he gave later is.
// - His press shows at once, before the daemon has answered: each clear
//   and each clear taken back is laid over what the daemon last told
//   (`laid`, `laidAfar`) until that bears it out (`borne`) or the daemon
//   refuses it, so a row never waits on a socket to leave or come back.
// Kept apart from Quickshell's types so its cases run in Qt's own engine
// (tests/waiting-cleared.qml).
.pragma library
.import "WaitingWord.js" as Word

// How his word stands on `item` of the folder's, `id` its key, by what
// he `settled` (WaitingWord.js's wordOn), with his clear weighed in:
// `cleared` where it is his word and the item asks what it asked then,
// and `back`, how "clear", where it asks otherwise since.
function wordOn(item, settled, id) {
    const put = settled?.notNow?.[id];
    const word = Word.wordOn(item, settled?.done?.[id], put, settled?.doneOn?.[id]);
    const clear = settled?.cleared?.[id];
    if (clear === undefined || word.gone || put?.at > clear.at || word.back?.at > clear.at) {
        return word;
    }
    const otherwise = Word.asksOtherwise(clear, item);
    if (otherwise !== null && otherwise.length === 0) {
        return { gone: false, putOff: false, cleared: true, back: null };
    }
    return { gone: false, putOff: false,
        back: { how: "clear", at: clear.at, anew: false, changed: otherwise ?? [] } };
}

// His word on each of the folder's to-dos he has one on, by its key:
// when he gave it, the latest of his done, his put-off and his clear,
// and whether it `stands` on that to-do as it is `asked` now. `wordOf`
// gives a to-do's key and his word on it, { id, word }. It is what
// tells one back under his word that leaves For You as answered, as
// under his word again, or as gone with no word of his (WaitingWord.js's
// tended).
function wordNow(asked, settled, wordOf) {
    const given = [settled?.done ?? {}, settled?.notNow ?? {}, settled?.cleared ?? {}];
    const at = (word, id) => (typeof word[id] === "number" ? word[id] : word[id]?.at ?? 0);
    const words = {};
    for (const id of [].concat(...given.map(word => Object.keys(word)))) {
        words[id] = { at: Math.max(...given.map(word => at(word, id))), stands: false };
    }
    for (const one of asked) {
        const { id, word } = wordOf(one);
        if (words[id] !== undefined) {
            words[id].stands = word.gone || word.putOff || word.cleared === true;
        }
    }
    return words;
}

// The folder's to-dos his clear stands on, for History: each { item,
// resolved }, when he cleared it. `wordOf` is as wordNow takes it.
function clearedOf(asked, settled, wordOf) {
    return asked.map(item => ({ item, told: wordOf(item) }))
        .filter(one => one.told.word.cleared === true)
        .map(one => ({ item: one.item, resolved: settled.cleared[one.told.id].at }));
}

// What the daemon's `record` of a far to-do tells of his clear: when he
// gave it, whether it still stands on what the to-do asks, and where
// not, what of its ask reads otherwise; null where his word on it is no
// clear.
function toldOf(record) {
    const joel = record.joel;
    if (joel?.said !== "cleared" || typeof joel.at !== "number") {
        return null;
    }
    return { at: joel.at, stands: record.state === "cleared",
        changed: Array.isArray(joel.changed) ? joel.changed : [] };
}

// Whether his clear is his word on a far `item`: the daemon tells it
// cleared, and no word kept at his side that holds on it (`word`, null
// for none) was given after the clear.
function hides(item, word) {
    const told = item.far.cleared ?? null;
    return told?.stands === true && !(word !== null && word.at > told.at);
}

// What a far to-do back under a word of his says of it. Under his clear,
// where he kept no `word` at his side on it or gave that one before the
// clear: which word and when, and what of its ask reads otherwise, as
// WaitingAfar.js's backOf says one back under a word kept at his side;
// null there where his clear still stands on it, or he gave none. Else
// what `backOf` says of the word kept at his side.
function farBack(item, word, backOf) {
    const told = item.far.cleared ?? null;
    const under = told === null || told.stands ? null
        : { how: "clear", at: told.at, anew: false, changed: told.changed };
    return word === undefined || under?.at > word.at ? under : backOf();
}

// The far to-dos his clear stands on, for History, as clearedOf gives
// the folder's. `wordOf` gives the word kept at his side that holds on
// one, or null.
function clearedAfar(afar, wordOf) {
    return afar.filter(item => hides(item, wordOf(item)))
        .map(item => ({ item, resolved: item.far.cleared.at }));
}

// The name a press of his is laid under: a far to-do's key apart from
// the folder's, since a key may be both. `id` is the folder's key.
function named(item, id) {
    return item.far === undefined ? id : `far:${item.far.key}`;
}

// His presses not yet borne out with one more: `how`, "clear" or
// "back", on `item` at `at`, the last press on a to-do being the one
// that stands.
function pressed(moves, name, how, press) {
    return Object.assign({}, moves, { [name]: { how, at: press.at, item: press.item } });
}

// His presses with the one under `name` given at `at` marked as kept by
// the daemon, which its telling has yet to bear out. One pressed since
// is another press.
function kept(moves, name, at) {
    if (moves[name]?.at !== at) {
        return moves;
    }
    return Object.assign({}, moves, { [name]: Object.assign({}, moves[name], { kept: true }) });
}

// His presses without the one under `name` given at `at`, which the
// daemon didn't keep. One pressed since stays.
function answered(moves, name, at) {
    if (moves[name]?.at !== at) {
        return moves;
    }
    const next = Object.assign({}, moves);
    delete next[name];
    return next;
}

// What he settled with each press on a folder's to-do laid over it: a
// clear as `lay` writes one (Waiting.js's settle), and a clear taken
// back by its word leaving. `settled` itself where no press is laid.
function laid(settled, moves, lay) {
    let next = settled;
    for (const name of Object.keys(moves).filter(one => moves[one].item.far === undefined)) {
        const move = moves[name];
        if (move.how === "clear") {
            next = lay(next, move.item, move.at);
        } else if (next?.cleared?.[name] !== undefined) {
            const cleared = Object.assign({}, next.cleared);
            delete cleared[name];
            next = Object.assign({}, next, { cleared });
        }
    }
    return next;
}

// The far to-dos with each press on one laid over what the daemon told
// of it: cleared at the press, or cleared no longer. `afar` itself where
// no press is on one of them.
function laidAfar(afar, moves) {
    const pressedOn = item => moves[named(item, "")] ?? null;
    if (!afar.some(item => pressedOn(item) !== null)) {
        return afar;
    }
    return afar.map(item => {
        const move = pressedOn(item);
        if (move === null) {
            return item;
        }
        const cleared = move.how === "clear" ? { at: move.at, stands: true, changed: [] } : null;
        return Object.assign({}, item, { far: Object.assign({}, item.far, { cleared }) });
    });
}

// His presses without those the daemon kept and its telling bears out:
// a clear once its word is told, given no earlier than the press, and
// one taken back once no clear is told. A far to-do told no longer has
// nothing left to bear out. One the daemon hasn't answered stays,
// whatever is told: a clear taken back before its record came would
// else go as borne out, and the row leave again as the record came.
// `moves` itself where none goes.
function borne(moves, settled, afar) {
    const far = {};
    for (const item of afar) {
        far[named(item, "")] = item.far.cleared ?? null;
    }
    const told = name => (moves[name].item.far === undefined
        ? settled?.cleared?.[name] ?? null : far[name] ?? null);
    const out = name => {
        const word = told(name);
        if (moves[name].kept !== true) {
            return false;
        }
        if (moves[name].item.far !== undefined && !(name in far)) {
            return true;
        }
        return moves[name].how === "clear" ? word !== null && word.at >= moves[name].at
            : word === null || word.stands === false;
    };
    const left = Object.keys(moves).filter(name => !out(name));
    if (left.length === Object.keys(moves).length) {
        return moves;
    }
    const next = {};
    for (const name of left) {
        next[name] = moves[name];
    }
    return next;
}

// The ask that clears a to-do, as the daemon's `record` of it gives it
// (`clear.ask`), or that takes his clear back (`back.ask`, where it is
// a clear's), each sent whole as given; null where the record gives
// none, as one not heard or told by an older daemon.
function askOf(record, how) {
    if (how === "clear") {
        return record?.clear?.ask ?? null;
    }
    const ask = record?.back?.ask ?? null;
    return ask?.act === "clearBack" ? ask : null;
}

// Both of a record's asks, { clear, back }, as a far to-do carries them.
function asksOf(record) {
    return { clear: askOf(record, "clear"), back: askOf(record, "back") };
}

// What a far to-do carries of his clear under `far`, from the daemon's
// `record` of it: what it tells of the clear (`cleared`, toldOf) and its
// asks (`clears`, asksOf).
function farOf(record) {
    return { cleared: toldOf(record), clears: asksOf(record) };
}

// What the foot says once the daemon didn't keep a press: by its
// refusal's `code`, "" where it gave no answer, a clear on a to-do that
// changed under the press, a clear it kept none of, or a clear it
// didn't take back. `words` are For You's (on.json's said).
function refusedSaid(how, code, words) {
    if (how === "back") {
        return words.clearKeptOn ?? "";
    }
    return ["changed", "unknown-item"].includes(code) ? words.clearChanged ?? ""
        : words.clearUnkept ?? "";
}

// What the journal is told of a press the daemon didn't keep: `name` as
// WaitingWord.js names a to-do, and the refusal's code, of letters and
// hyphens alone, or that it gave no answer.
function refusedLine(how, name, code) {
    const why = code === "" ? "no answer" : code;
    return how === "back"
        ? `the to-do daemon didn't take back the person's clear on ${name} (${why}), so it`
            + " stays cleared"
        : `the to-do daemon didn't keep the person's clear on ${name} (${why}), so its row`
            + " stands again";
}
