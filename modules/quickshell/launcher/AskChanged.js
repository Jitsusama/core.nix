// An ask its session raised in place of another, saying something else after a word
// of Joel's reached it: a line he typed there, a pick or his key. He has reason to
// think the ask done, so where it is shown says it changed (VV0WMB's ruling,
// 2026-12-17). Its session says when his word came on the want
// (`changedAfterPersonsWord`), which the agents daemon serves as said (its wants.rs's
// changed_after_word); nearly every want says none. For You's row says it at its
// side and in its drawer (Now.qml's changedSaid) and Super+N's letter last under
// what led to it (LetterPile.qml's saysOf), so tests/letters.qml holds what both
// read here.
//
// And one its session raised over another of its want with no word of his between:
// the row keeps its place and its beginning and takes the new ask's words, so it
// read as one thing standing where two were asked (a rerun's row became a merge's
// nineteen seconds on, his laptop, 2026-12-18). A changed ask under one want says
// it changed (DM2UB0's ruling, that day): For You's row says so from when the
// shell's bell kept it as taking the other's place (Sessions.qml's wantTook), in
// the words `took` fills, where its want marks no word of his.
.pragma library

// When the word of his came that `want` says it changed after, in milliseconds, or
// NaN where it says none or one that is no time.
function came(want) {
    return typeof want?.changedAfterPersonsWord === "string"
        ? Date.parse(want.changedAfterPersonsWord) : Number.NaN;
}

// `words` with its moment filled in, as `clock` says the time his word came, or ""
// where `want` says no such time.
function said(want, words, clock) {
    const at = came(want);
    return Number.isFinite(at)
        ? String(words ?? "").replace("{clock}", () => String(clock(at))) : "";
}

// `words` with its moment filled in, as `clock` says the time `at`, in milliseconds,
// that an ask took the place of another of its want, or "" where `at` is no time.
function took(at, words, clock) {
    return Number.isFinite(at)
        ? String(words ?? "").replace("{clock}", () => String(clock(at))) : "";
}

// The line a letter says of it, apart and kept where what led to the ask is cut, as
// the line of an answer asked again past is (Letters.js's againSaid): none where
// `want` says no such time.
function line(want, tells, clock) {
    const told = said(want, tells?.changedAfter, clock);
    return told === "" ? [] : [{ said: told, hung: false, apart: true, kept: true }];
}
