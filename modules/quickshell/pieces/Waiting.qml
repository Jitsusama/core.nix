// Notices that came and went while Joel wasn't looking (Notices.qml): how
// many, and from whom. It's true while any wait to be seen, and then it
// wants him, unless notices are being held on purpose, when the margin says
// so instead (DoNotDisturb.qml). One still on screen isn't waiting yet. A
// critical one is For You's, whose letter says it (ForYou.qml), but for
// pi's of a session gone that had its card, which has no row and so no
// count, and whose card says it once it's up (Holding.js); the rest are
// what came lately. Where the machine draws no card every notice waits
// from the start, and this is how one that isn't critical is told at
// all: one letter beside the cat, however many came (`letters`), for
// those Desktop lists, where Super+N leads (Lately.js's calm). Where
// it draws cards each had its card, and where only critical ones wait
// For You's letter says them, so it lays none then and the margin
// leaves it out, Now alone listing it (`collected`), as before.
import qs
import QtQuick
import "Drawers.js" as Drawers
import "../launcher/Lately.js" as Lately

Piece {
    id: piece

    readonly property var missed: Notices.waiting
    readonly property var senders: [...new Set(missed.map(notice => notice.app))]
    // The chord that opens the notices, beside the action that does: none
    // where Super+N opens what needs him next instead (`notices.opens`).
    readonly property var opening: Shortcuts.actions
        .find(action => action.opens === "notices") ?? { chord: [] }

    active: missed.length > 0 && !Quiet.on
    wants: active
    // The sources whose own piece says what's done with, as Now.qml reads
    // them for Desktop: Slack while its daemon answers.
    readonly property var answering: Facts.all.filter(fact => fact.piece?.present
        && fact.piece.answers).map(fact => fact.piece.lately)
    letters: !Options.notices.cards && Lately.calm(missed, answering, Quiet.on) ? 1 : 0
    collected: letters === 0
    hue: "voice"
    // Who sent what's waiting, each with how many, under Now's row
    // (Drawers.js).
    // Made again only as there come to be some or none, not at each line
    // the notices daemon sends: a new one moved every reader of the piece.
    readonly property bool any: missed.length > 0
    drawer: any ? () => Object.assign({ title: piece.title },
        Drawers.notices(piece.missed, Words.of("on:notices").said)) : null
    value: `${missed.length} waiting`
    title: "Notices"
    hint: missed.length === 1 ? "A notice came in" : `${missed.length} notices came in`
    context: senders.length === 0 ? ""
        : senders.length === 1 ? `from ${senders[0]}`
        : `from ${senders[0]} and ${senders.length - 1} more`
    actions: [{
        glyph: Words.glyph("verb:notices:show"),
        name: Words.name("verb:notices:show"),
        verb: Words.verb("verb:notices:show"),
        // What the foot says its Return ends, since it ends their waiting
        // itself and the step into the list ends nothing (Notices.qml's shown).
        verbSaid: (Words.of("verb:notices:show").said ?? {}).seen ?? "",
        chord: opening.chord,
        // The launcher's place it goes into (Piece.qml's actions).
        into: "notices",
        // Ended once the list stands, so its rows aren't made again under
        // the step that lists them.
        run: shell => {
            shell.launcher.into("notices");
            Notices.shown();
        }
    }, {
        glyph: Words.glyph("verb:notices:seen"),
        name: Words.name("verb:notices:seen"),
        verb: Words.verb("verb:notices:seen"),
        stays: true,
        run: () => Notices.seen()
    }]
}
