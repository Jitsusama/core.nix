// What a daemon's answer to a place's search found, as ReadyRows.qml holds
// it beside the rows the watch serves (ready-rows.md's search), and what
// the find's head says of the rows found (Launcher.qml's `narrowed`), and
// tests/ready-rows.qml runs it in Qt's own engine. It's apart from
// ReadyRows.js, which words rows, because a search only orders them.
.pragma library

// What a daemon's answer to a search of `words` found: its keys best
// first, the letters of each name it matched, and the rows it found that
// the watch never served, as Capture's taken files are, a few thousand of
// which Recent serves nine. Those come wrapped as the stream wraps a row,
// so they're read as any record is. Its grade is the daemon's where it
// says one, as Emoji's says 1 for a best found only loosely, else 0. How
// many it found is the daemon's where it says, past the keys it answers
// with, as Emoji's answers a hundred of all it found, else its keys'. No
// answer yet is `words` null, with nothing found.
function foundOf(words, answer) {
    const rows = {};
    for (const [key, row] of Object.entries(answer?.rows ?? {})) {
        rows[key] = { key, kind: "row", row };
    }
    const keys = answer?.keys ?? [];
    return {
        words: answer ? words : null,
        keys,
        marks: answer?.marks ?? {},
        grade: answer?.grade ?? 0,
        found: answer?.found ?? keys.length,
        rows
    };
}

// Whether two answers to the same words found the same: the same keys in the same order,
// as many past them, the same letters of each name and the same rows, as their daemon wrote
// them. An answer asked again as the things searched changed is drawn only where it isn't
// (ReadyRows.qml's `foundAfresh`), so a change that moves nothing found makes no row again.
function same(one, other) {
    return (
        one.words === other.words &&
        one.found === other.found &&
        one.grade === other.grade &&
        one.keys.join("\n") === other.keys.join("\n") &&
        JSON.stringify(one.marks) === JSON.stringify(other.marks) &&
        one.keys.every(
            (key) => JSON.stringify(one.rows[key]) === JSON.stringify(other.rows[key]),
        )
    );
}

// The keys of the rows `one` found that `other`, an answer to the same words, writes
// otherwise or doesn't hold: the rows made of the first that are made again as the second
// takes its place (ReadyRows.qml's `foundAfresh`). The rest stand as made, since a row is
// made of its record alone, so one cell's change no longer makes every found row again.
function rewritten(one, other) {
    return Object.keys(one.rows).filter(
        (key) => JSON.stringify(one.rows[key]) !== JSON.stringify(other.rows[key]),
    );
}

// What the find's head says it found among `matches`, the rows shown, in `field`'s words
// (words.json's field.found and field.foundOf): "2 found", or "2 of 7 found" where the held
// place's daemon found `past` more than it listed. A row a steadying refresh kept dimmed where it
// was, gone from what its source answers last (Steady.kept's `went`), is no longer found, so it
// isn't counted (ZINAWZ's F8), and where every row went the head says nothing. A row its source
// draws dimmed itself is still one it found.
function foundSaid(matches, past, field) {
    const count = matches.filter(row => !row.went).length;
    if (count === 0) {
        return "";
    }
    return past > 0
        ? (field.foundOf ?? "")
              .replace("{count}", String(count))
              .replace("{all}", String(count + past))
        : (field.found ?? "").replace("{count}", String(count));
}

// The record of a row a search found: the watch's where it serves one, so
// a change naming it replaces the answer's, else the answer's own, else
// null for a key served by neither.
function foundRecord(found, held, key) {
    return held[key] ?? found.rows[key] ?? null;
}

// The one key of those found whose row home makes: the one picked most for what's typed
// (`learned`, by the key a row is made with, which `madeAs` says of a found key), as
// the launcher puts what was picked before first, else the best found; null where
// nothing was. Home lists one row of a place's find, so only that one is made there.
function best(keys, learned, madeAs) {
    let first = keys[0] ?? null;
    let most = 0;
    for (const key of keys) {
        const weight = learned[madeAs(key)]?.weight ?? 0;
        if (weight > most) {
            first = key;
            most = weight;
        }
    }
    return first;
}

// Whether a change moves what a search found among: a row placed before
// it or after, which the daemon must be asked of again. A row served with
// no order, one a search found that's ahead and so served whole, only
// replaces the answer's copy, which stands, as a drawer served apart
// changes no row's place.
function reranks(before, now, moved) {
    const either = new Set(before.concat(now));
    return moved.some(key => either.has(key));
}

// Whether a place's headline says the things its search finds among changed since the
// stamp held: its `moved`, the daemon's clock when something it heard last changed them
// (the seam's Cells), read only for whether it differs, never as more or less, since a
// daemon begun again may say an earlier one. A headline with none says nothing moved, and
// the first one heard, with none held, only says where the stamp stands: what was found
// was asked for no earlier than the watch that says it.
function stamped(held, said) {
    return said !== undefined && said !== null && held !== null && said !== held;
}
