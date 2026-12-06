.pragma library

// How a place's search of its daemon stands, for a check that fails
// waiting on its rows to say why: a red of Emoji's history, stepped into
// from the main search with words typed, showed its rows gone and no answer
// taken in 30 s, and nothing it printed said whether the place had asked,
// lost its daemon or was still waiting (2026-12-06). ReadyRows.qml says a
// search's state from these, and the launcher says the held place's.
//
// In two parts, since they move at different paces. A search's turns move
// once an ask, an answer or a loss, so the showing report says them: with
// reports on the report is a binding, made again when anything it read
// moves. A line that moves a row while an answer is held lets the answer
// go and asks again, so it is two turns. Its link's counters move with
// every line the daemon says, so only the launcher's searching call says
// those; read by the report, each line inside a place would make the whole
// report again and say it again with nothing shown changed.

// A search's turns, of the ReadyRows it goes through: what's asked, the
// words of the answer held, how many keys it held and how many the daemon
// said it found, what waits for the daemon to come back or was asked again
// as it did, the same of what's typed inside a row, how many searches the
// launcher's closing ended, and whether the daemon can't search.
function turns(rows) {
    return {
        asking: rows.asking,
        reasked: rows.reasked,
        lostTwice: rows.lostTwice,
        foundWords: rows.found.words,
        keysHeld: rows.found.keys.length,
        foundAll: rows.found.found,
        lost: rows.lost?.words ?? null,
        typedAsking: rows.typedAsking,
        typedReasked: rows.typedReasked,
        typedLost:
            rows.typedLost === null ? null : `${rows.typedLost.within}\n${rows.typedLost.words}`,
        ended: rows.searchesEnded,
        searchless: rows.searchless,
    };
}

// Its link's counters: how many asks it has sent, the finds unanswered,
// whether it is wired and how many lines it has heard.
function link(rows) {
    const wired = rows.link;
    return {
        asked: wired?.asked ?? null,
        awaiting: Object.keys(wired?.awaited ?? {}),
        wire: Boolean(wired?.wire),
        heard: wired?.linesHeard ?? null,
    };
}

// The held place's turns, for the showing report, of the rows it searches
// through, under the `place` those rows are of, so a reader knows whose
// search it reads. The place is the deepest step held that has a source,
// since the launcher sends what's typed to that source and to none above
// it, and a step with none beneath it is one of its rows. Null at home
// and where that source names no rows it searches through (Provider.qml's
// searchedThrough), the place above's turns being no word on a search
// that isn't sent to it.
function placeTurns(held) {
    const sources = held
        .map(holding => holding?.row?.from ?? null)
        .filter(from => from !== null);
    const rows = sources[sources.length - 1]?.searchedThrough ?? null;
    return rows === null ? null : Object.assign({ place: rows.place ?? null }, turns(rows));
}
