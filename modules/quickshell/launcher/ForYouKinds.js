// The four kinds of entry For You holds, each told on its row before any
// word (O3RDTN's design, ruled by VV0WMB, 2026-12-18; the person the same
// day: "the sub-resource types were not thought through and are often
// confusing to me"). A kind is what he does with an entry: he answers an
// ask, does a to-do, opens a look and reads a notice. Which menu an entry
// stands in is another matter, ForYou.js's bands'. Apart from the
// launcher, so tests/for-you-kinds.qml holds it in Qt's own engine.
.pragma library

// The four, in the order the design lists them, each by the word `:filter`
// takes for it.
const KINDS = ["ask", "to-do", "look", "notice"];

// Each kind's mark, by the theme's name for it (modules/theme/glyphs.nix).
// No menu wears one of these: a place and a kind of thing in it are two
// meanings.
// The table has no prototype, so a word every object answers to, as
// constructor, wears no mark (ForYouFilter.js's table says why).
const MARKS = Object.assign(Object.create(null),
    { ask: "reply", "to-do": "waitsOnJoel", look: "look", notice: "notifications" });

// What For You lists an item as (Now.qml's forYouItems says each `kind`)
// that is a look however it came: one left to look at, one left to read
// and a thing to try.
const LOOKED_AT = ["look", "read", "try"];

// The kind of one of For You's items, by what he does with it. What a
// session asks is an ask, and so is a look that waits on a pick of his
// (`picks`), since he answers it. A look that only shows, one left to
// read and a thing to try are looks: he opens each. What a program tells
// him is a notice, a session's own notice among them, and so is an answer
// of his that reached nobody (`unreached`), which he only reads. All else
// is his to do and then say done: a to-do, the sessions to reopen, a
// session that stands not presenting, and what a source gives For You as
// one. A source that knows its row's kind better than how it is listed
// says so (`entry`, one of the four), and that wins: Sound's offer to
// choose by ear is listed as a thing to try, so it waits in Might
// Interest You, and is his to do (O3RDTN, 2026-12-18).
function of(item) {
    if (KINDS.includes(item?.entry)) {
        return item.entry;
    }
    const listed = String(item?.kind ?? "");
    if (listed === "agent") {
        return "ask";
    }
    if (listed === "notice" || item?.unreached === true) {
        return "notice";
    }
    if (LOOKED_AT.includes(listed)) {
        return item?.picks === true ? "ask" : "look";
    }
    return "to-do";
}

// The theme's name for a kind's mark, "" for a word that is no kind.
function markOf(kind) {
    return MARKS[kind] ?? "";
}
