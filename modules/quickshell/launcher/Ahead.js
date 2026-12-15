.pragma library

// The chords' places drawn ahead, unseen, once home is (Launcher.qml's
// placesAheadBegin): which of them, why none, and what the journal says
// as the drawing ends.
//
// `card` is how the launcher stands as home's own drawing ends: why that
// drawing leaves the places undrawn (`unable`, "" where its frames came),
// whether an opening has drawn the card since the shell started
// (`opened`), whether the card is `shut`, whether it holds home
// (`homeHeld`), whether the screen may be `shared`, and each chord's place
// as it's `kept`: its `name`, how many `rows` it was kept with, and
// whether a source leads to it (`led`), which is kept with none and has
// its rows laid ahead apart (Wanted.laidAhead).
//
// Gives the places to draw, in the chords' order, and why none is. An
// opening has drawn the card it opened and its closing leaves it as it
// wants it; a card that isn't shut is the person's; one not holding home
// would be left on a place; and under a share the card is drawn all but
// clear, which draws nothing an opening draws.
function places(card) {
    const why = undrawn(card);
    if (why !== "") {
        return { names: [], why };
    }
    const names = card.kept.filter(place => !place.led && place.rows > 0).map(place => place.name);
    return { names, why: names.length > 0 ? "" : "no chord's place was kept with rows" };
}

// Why the card as it stands has no place drawn ahead, "" where it may.
function undrawn(card) {
    if (card.unable !== "") {
        return card.unable;
    }
    if (card.opened) {
        return "an opening had drawn the card";
    }
    if (!card.shut) {
        return "the card wasn't shut";
    }
    if (!card.homeHeld) {
        return "home wasn't held";
    }
    return card.shared ? "the screen may be shared" : "";
}

// What the journal says as the drawing ends: how many of the places due
// were `drawn` `of` how many and, cut short, `at` which place and `why`,
// or that none was due and why. Counted against those due, so a start
// that drew some reads apart from one that drew all.
function said(ended) {
    if (ended.of === 0) {
        return `places drawn ahead after home, none, as ${ended.why}`;
    }
    const cut = ended.why === "" ? "" : `, cut short at ${ended.at} ${ended.why}`;
    return `places drawn ahead after home, ${ended.drawn} of ${ended.of}${cut}`;
}
