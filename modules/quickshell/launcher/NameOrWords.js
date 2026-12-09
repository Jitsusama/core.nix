// What a collection's search answers where each of its rows is found by
// its name or by what else it says, its note and side (`also`, a text
// Fuzzy.js keeps): the rows what's typed finds either way, each by the
// better of the two, only those of the best grade found, the best score
// first. Machines and Receptors both search so, and said in each it was
// the same sixteen lines twice.
.pragma library
.import "../Fuzzy.js" as Fuzzy

const MISSED = { score: -1 };
// The grade of nothing found, past every grade a match has.
const WORST = 3;

// A row's match by one of its texts, or none where the text lacks a
// letter typed, which its mask says without matching it.
function matchOf(text, typed, need) {
    return (text.mask & need) === need ? Fuzzy.match(text, typed, false) : MISSED;
}

function found(rows, typed) {
    const words = Fuzzy.words(typed);
    const need = Fuzzy.letters(words);
    const matched = [];
    for (const row of rows) {
        const byName = matchOf(row.prepared, words, need);
        const byWords = matchOf(row.also ?? row.prepared, words, need);
        const best = byName.score >= byWords.score ? byName : byWords;
        if (best.score >= 0) {
            matched.push({ score: best.score, grade: best.grade, row });
        }
    }
    const grade = Math.min(WORST, ...matched.map(one => one.grade));
    const kept = matched.filter(one => one.grade === grade)
        .sort((one, other) => other.score - one.score);
    return { rows: kept.map(one => one.row), grade };
}
