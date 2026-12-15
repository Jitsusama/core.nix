.pragma library

// The chords' places drawn ahead, unseen, once home is (Launcher.qml's
// placesAheadBegin): whether any may be, which, whose turn it is, and what
// the journal says as the drawing ends.

// Why the card as it stands has no place drawn ahead, "" where it may.
//
// `card` is how the launcher stands as home's own drawing ends: why that
// drawing leaves the places undrawn (`unable`, "" where its frames came),
// whether an opening has drawn the card since the shell started
// (`opened`), whether the card is `shut`, whether it holds home
// (`homeHeld`) and whether the screen may be `shared`. An opening has
// drawn the card it opened and its closing leaves it as it wants it; a
// card that isn't shut is the person's; one not holding home would be left
// on a place; and under a share the card is drawn all but clear, which
// draws nothing an opening draws.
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

// The places to draw, in the chords' order, of each chord's place as it's
// `kept`, by its `name` and how many `rows` it was kept with: one kept
// with none has nothing an opening into it would draw.
function places(kept) {
    return kept.filter(place => place.rows > 0).map(place => place.name);
}

// What the turn `at` puts in the card, of `count` places due: a "place"
// for each, then "home", put back and drawn last so the card is left
// holding it, and "" once that's drawn, which ends it.
function turn(at, count) {
    if (at < count) {
        return "place";
    }
    return at === count ? "home" : "";
}

// What the journal names a drawing cut short at the turn `at` as cut
// short at: the place of `names` it was drawing, or home after the last.
function cutAt(at, names) {
    return turn(at, names.length) === "place" ? names[at] : "home";
}

// What the journal says as the drawing ends: how many of the places due
// were `drawn` `of` how many and, cut short, `at` which place and `why`,
// or that none was due and why: where the card might have been drawn, no
// chord's place was kept with rows. Counted against those due, so a start
// that drew some reads apart from one that drew all.
function said(ended) {
    if (ended.of === 0) {
        const why = ended.why === "" ? "no chord's place was kept with rows" : ended.why;
        return `places drawn ahead after home, none, as ${why}`;
    }
    const cut = ended.why === "" ? "" : `, cut short at ${ended.at} ${ended.why}`;
    return `places drawn ahead after home, ${ended.drawn} of ${ended.of}${cut}`;
}
