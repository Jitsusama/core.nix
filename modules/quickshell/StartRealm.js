.pragma library

// The realm of a start: what its row in the launcher draws of the realm
// the start will be in, and whether the pi it begins is left the word
// that he chose that realm (Sessions.qml's realmDrawn and chose). Kept
// apart from SessionStarts.js, which makes the start's words and has no
// room for more.

// What sets a note's items apart, as a row draws them (launcher/Reading.js's
// ITEMS_APART), by which a note's first item is read.
const ITEMS_APART = " \u00b7 ";

// The word a start of his leaves on the pi it begins, that he chose its
// realm, as the harness reads it there (its presence-realm.ts).
function choseWord() {
    return ["PI_REALM_CHOSEN_BY=launcher"];
}

// The realm a start's row draws, first in its note (Sessions.qml's
// realmDrawn): `realm`, the one the start will be in, where two or more
// are `linked`, and none where one is or none, since there a realm's name
// tells no start from another.
function drawn(linked, realm) {
    return linked > 1 ? realm : "";
}

// What a start of his leaves on the pi it begins (Sessions.qml's chose):
// the word where one realm is `linked`, since there his press could have
// meant no other; and where two or more are, only if the row he pressed
// showed the realm the start goes `into` first in its note, `noted` being
// that note as it was drawn, fitted to its row's width. A row that showed
// no note, another's first item or a realm given way for want of room is
// no choice of that realm, and neither is a start no row was pressed for.
function chose(linked, noted, into) {
    const showed = linked > 1 && into !== "" && noted.split(ITEMS_APART)[0] === into;
    return linked === 1 || showed ? choseWord() : [];
}
