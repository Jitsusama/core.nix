// Do not disturb (Quiet.qml): until when notices are held, and how many
// have been. It's a mode, so it's true the whole time it's on, whether Joel
// turned it on or the screen being shared did.
import qs
import QtQuick
import "Drawers.js" as Drawers

Piece {
    id: piece

    readonly property string ends: Quiet.kept && Quiet.until > 0
        ? Qt.formatDateTime(new Date(Quiet.until), "HH:mm") : ""
    // The chord that opens the notices, beside the action that does: none
    // where Super+N opens what needs him next instead (`notices.opens`).
    readonly property var opening: Shortcuts.actions
        .find(action => action.opens === "notices") ?? { chord: [] }
    readonly property int held: Quiet.held.length

    active: Quiet.on
    // On only because the screen is shared, the share's mark says it; on
    // because niri hasn't said who sees the screen, no share's mark stands,
    // so this one does.
    collected: !Quiet.kept && !Quiet.unheard
    hue: "voice"
    value: Quiet.lasts
    title: "Do Not Disturb"
    // Since when, how many it has held and why it's on, under Now's row
    // (Drawers.js).
    drawer: () => Object.assign({ title: piece.title }, Drawers.quiet({
        since: Quiet.began > 0 ? Qt.formatDateTime(new Date(Quiet.began), "HH:mm") : "",
        held: piece.held,
        kept: Quiet.kept,
        unheard: Quiet.unheard
    }, {
        named: id => Words.name(id),
        said: Words.of("on:quiet").said,
        tells: Words.of("on:quiet").tells
    }))
    hint: `Do Not Disturb ${Quiet.lasts}` + (held === 0 ? "" : `, ${held} held`)
    context: held === 0 ? "nothing held yet" : held === 1 ? "1 notice held" : `${held} notices held`
    actions: [{
        glyph: Theme.glyph.ringing,
        name: Quiet.kept ? "End It Now" : "Let Notices Show",
        stays: true,
        run: () => Quiet.end()
    }].concat(ends !== "" ? [{
        glyph: Words.glyph("verb:on:quiet:more"),
        name: Words.name("verb:on:quiet:more"),
        verb: Words.verb("verb:on:quiet:more"),
        stays: true,
        run: () => Quiet.more(60)
    }] : [], held > 0 ? [{
        glyph: Words.glyph("verb:on:quiet:held"),
        name: Words.name("verb:on:quiet:held"),
        verb: Words.verb("verb:on:quiet:held"),
        chord: opening.chord,
        // The launcher's place it goes into (Piece.qml's actions).
        into: "notices",
        run: shell => shell.launcher.into("notices")
    }] : [])
}
