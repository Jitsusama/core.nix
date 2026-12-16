// What an opened letter says of itself in the launcher's card, between the
// head's hairline and its rows: what led to it, in its source's own words,
// and under them one line saying how it stands, what it holds up at the
// left and since when at the right (LetterPile.qml's head). It stands in
// the card, never in the drawer, so it stays on screen while he moves over
// the letter's answers, where a row's drawer went the moment he left the
// row saying what it is (Joel, 2026-12-14: "it is also super important if
// I am given a choice dialog that I have the context needed to handle it
// in that dialog. i have a lot of concurrent stuff going on. i also don't
// have in my head the context the agent has been working through").
//
// It's as tall as its lines and no taller, each a Words pitch, with the
// room a taller row keeps over its first line and under its last
// (docs/design.md, Rows tile), so it stands on the beat the rows do, and
// the launcher takes its height from the rows' room (Launcher.qml's
// letterTall). Its words start on the rows' names' column and end on the
// card's inset, as a row's do.
import qs
import QtQuick
import "../Bands.js" as Bands

Item {
    id: letter

    // What it says, `{ led, left, stands, when }` (Letters.headSaid), or
    // null with no letter.
    property var says: null
    // The card's inset, and where the rows' names start past it.
    property real inset: 0
    property real textAt: 0

    readonly property string led: String(says?.led ?? "")
    // What stands in what led to it's place where its source left that
    // out, said in the launcher's own voice since the words are its own.
    readonly property string leftOut: led === "" ? String(says?.left ?? "") : ""
    readonly property string stands: String(says?.stands ?? "")
    readonly property string when: String(says?.when ?? "")
    readonly property bool told: led !== "" || leftOut !== ""
    readonly property bool standing: stands !== "" || when !== ""
    // Four lines of what led to it at most, which with its line under them
    // is three rows of the eight, leaving the question and four rows in
    // view; a source's longer words end in an ellipsis here and are whole
    // one Return away, where they were written.
    readonly property int most: 4
    readonly property real pitch: Theme.level.words.pitch
    readonly property real room: Theme.space.rung.apart
    readonly property int lines: (told ? words.lineCount : 0) + (standing ? 1 : 0)
    // How tall it stands: nothing, with nothing to say.
    readonly property real tall: lines === 0 ? 0 : 2 * room + lines * pitch
    // Whether its words are cut short of what its source said, and what
    // it draws, for the launcher's report.
    readonly property bool cut: told && words.truncated
    readonly property var drawn: ({
            led: letter.told ? words.text : "",
            lines: letter.told ? words.lineCount : 0,
            cut: letter.cut,
            stands: letter.standing ? stood.text : "",
            when: letter.standing ? since.text : ""
        })

    implicitHeight: tall

    TextMetrics {
        id: capitals
        text: "H"
        font: words.font
    }
    TextMetrics {
        id: smalls
        text: "x"
        font: words.font
    }

    // Where a line's baseline stands in its pitch, its capitals centred
    // there as a row's are in its band.
    readonly property real base: Bands.baseline(pitch, capitals.tightBoundingRect.height,
        smalls.tightBoundingRect.height)

    Text {
        id: words
        objectName: "letterLed"
        x: letter.inset + letter.textAt
        y: letter.room + letter.base - baselineOffset
        width: Math.max(0, letter.width - x - letter.inset)
        visible: letter.told
        text: letter.led !== "" ? letter.led : letter.leftOut
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        maximumLineCount: letter.most
        elide: Text.ElideRight
        lineHeight: letter.pitch
        lineHeightMode: Text.FixedHeight
        color: letter.led !== "" ? Theme.text : Theme.muted
        font.family: letter.led !== "" ? Theme.level.words.family : Theme.level.voice.family
        font.italic: letter.led === "" && Theme.level.voice.italic
        font.pointSize: letter.led !== "" ? Theme.level.words.pointSize
            : Theme.level.voice.pointSize
        font.variableAxes: letter.led !== "" ? Theme.level.words.variableAxes
            : Theme.level.voice.variableAxes
    }

    // How it stands, a line under its words on their column, and since
    // when at the far end on the same baseline, as a row's note is: the
    // one gives way to the other, which says a time and is never cut.
    Text {
        id: stood
        objectName: "letterStands"
        x: words.x
        y: letter.room + (letter.told ? words.lineCount : 0) * letter.pitch + letter.base
            - baselineOffset
        width: Math.max(0, since.x - x - (since.text === "" ? 0 : Theme.space.rung.groups))
        visible: letter.standing
        text: letter.stands
        textFormat: Text.PlainText
        elide: Text.ElideRight
        color: Theme.muted
        font.family: Theme.level.note.family
        font.pointSize: Theme.level.note.pointSize
        font.weight: Theme.level.note.weight
        font.features: Theme.level.note.features
    }

    Text {
        id: since
        objectName: "letterWhen"
        x: letter.width - letter.inset - implicitWidth
        anchors.baseline: stood.baseline
        visible: letter.standing
        text: letter.when
        textFormat: Text.PlainText
        color: Theme.muted
        font.family: Theme.level.note.family
        font.pointSize: Theme.level.note.pointSize
        font.weight: Theme.level.note.weight
        font.features: Theme.level.note.features
    }
}
