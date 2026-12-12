// Whether this desktop marks Joel away from it (Sessions.qml's markedAway),
// and since when. While the mark stands the want bell and the knock make
// no sound, and only a word that he's back takes it off: one said at
// night held every sound through the next day at the desk, with nothing
// on the screen to say so. It's a mode, so it never holds unseen.
import qs
import QtQuick
import "Drawers.js" as Drawers

Piece {
    id: piece

    // The day with the time, since a mark stands over a night or a
    // weekend as often as an hour: "Fri 22:10". Nothing where the mark
    // bears no time.
    readonly property string since: Sessions.markedSince > 0
        ? Qt.formatDateTime(new Date(Sessions.markedSince), "ddd HH:mm") : ""

    active: Sessions.markedAway
    value: since === "" ? "on" : `since ${since}`
    title: Words.name("on:away")
    hint: since === "" ? title : `${title} since ${since}`
    context: Words.of("on:away").said.holds
    // Since when and what the mark holds, under Now's row (Drawers.js).
    drawer: () => Object.assign({ title: piece.title }, Drawers.away({ since: piece.since }, {
        named: id => Words.name(id),
        said: Words.of("on:away").said,
        tells: Words.of("on:away").tells
    }))
}
