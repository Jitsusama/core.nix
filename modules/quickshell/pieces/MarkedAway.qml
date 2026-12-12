// Whether this desktop marks Joel away from it (Sessions.qml's markedAway),
// and since when. While the mark stands the want bell and the knock make
// no sound, his safe word's knock apart where the machine sets a knock's
// sound at all, and only a word that he's back takes it off: one said at
// night held every sound through the next day at the desk, with nothing
// on the screen to say so. It's a mode, so it never holds unseen: its
// mark stands in the margin, and Now's row says since when.
import qs
import Quickshell
import QtQuick
import "AwayMark.js" as AwayMark
import "Drawers.js" as Drawers

Piece {
    id: piece

    // The mark's words, none where the vocabulary has no such thing, as one
    // a machine sets whole may not: the piece still says the mark stands.
    readonly property var said: Words.of("on:away").said ?? ({})
    readonly property var tells: Words.of("on:away").tells ?? ({})
    // Whether the node that says the mark hasn't answered this watch
    // whole: its socket gone, its hello said and its answer not yet here,
    // or no node at all. The mark is kept as last read through each of
    // those (PiSource's markKind, Daemon.qml's answeredThisWatch), so it
    // may have come off since, and the drawer says so. The node's own word
    // isn't read: it turns at the hello, before what is held is this
    // watch's (a council, 2026-12-12).
    readonly property bool unheard: PiSource.markKind?.answeredThisWatch !== true
    // Whether a knock has a sound to make here. The machine may set none
    // (`sounds.addressed`), and then his safe word knocks no more than a
    // message does (Knocks.qml), so the note may promise him no knock.
    readonly property bool knocks: (Options.sounds.addressed ?? "") !== ""
    // The time its line is read at, and whether its clock runs, which it
    // does while the piece is lit and only then: shown so a case holds
    // both (tests/marked-away.qml).
    readonly property real readAt: clock.date.getTime()
    readonly property bool ticking: clock.enabled
    // Its side and its drawer's fact (AwayMark.js), made again as the
    // minute turns while it's lit, so "yesterday" is said from midnight.
    readonly property var line: AwayMark.line(Sessions.markedSince, readAt,
        Object.assign(AwayMark.words(said), {
            date: (date, format) => Qt.formatDate(date, format)
        }))

    // The press that says he is back: not yet written, its cases first
    // (tests/marked-away.qml), so a look finds no door and a press does
    // nothing.
    property bool asking: false
    property var press: null
    property int looked: 0
    function look() {
        if ((Options.backDoor?.there ?? []).length > 0)
            looked += 1;
    }
    function say() {
    }
    onActiveChanged: {
        if (active)
            look();
    }

    active: Sessions.markedAway
    value: line.value
    title: Words.name("on:away")
    context: String((knocks ? said.holds : said.soundless) ?? "")
    // The whole day it has stood since and how it comes off, under Now's
    // row, which says what it holds as the row's note (Drawers.js).
    drawer: () => Object.assign({ title: piece.title }, Drawers.away({
        since: piece.line.whole,
        unheard: piece.unheard
    }, {
        named: id => Words.name(id),
        said: piece.said,
        tells: piece.tells
    }))

    SystemClock {
        id: clock
        enabled: piece.active
        precision: SystemClock.Minutes
    }
}
