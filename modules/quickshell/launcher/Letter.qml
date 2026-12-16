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
// (docs/design.md, Rows tile), and the launcher takes its height from the
// rows' room (Launcher.qml's letterTall), which it makes taller first
// where the card's own doesn't hold them (Letters.js's laid). Its words
// start on the rows' names' column and end on the card's inset, as a
// row's do.
import qs
import QtQuick
import "../Bands.js" as Bands
import "../Reading.js" as Reading

Item {
    id: letter

    // What it says, `{ led, left, stands, when, cuts }` (LetterPile.qml's
    // head), or null with no letter.
    property var says: null
    // The card's inset, and where the rows' names start past it.
    property real inset: 0
    property real textAt: 0
    // How many lines of what led to it the card has room for, as the
    // launcher lays the card (Launcher.qml's letterLaid): all of them
    // where the card, grown as tall as its screen lets it, holds them
    // over its question and answers, and else no fewer than three
    // (E6N55C, 2026-12-16: "what led to the question is never cut below
    // three lines").
    property int most: least
    readonly property int least: 3

    readonly property string led: String(says?.led ?? "")
    // What stands in what led to it's place where its source left that
    // out, said in the launcher's own voice since the words are its own.
    readonly property string leftOut: led === "" ? String(says?.left ?? "") : ""
    readonly property string whole: led !== "" ? led : leftOut
    readonly property string stands: String(says?.stands ?? "")
    readonly property string when: String(says?.when ?? "")
    readonly property bool told: whole !== ""
    readonly property bool standing: stands !== "" || when !== ""
    readonly property real pitch: Theme.level.words.pitch
    readonly property real room: Theme.space.rung.apart
    // How many lines what led to it takes whole, at the width it's drawn
    // at and whatever room it's given (fit), and with it what the card
    // is laid by: the lines under those, the room over and under them
    // all, a line's pitch and the fewest lines it's ever cut to. None of
    // them follows the height the card then takes, so the card's height
    // is settled once as a letter opens (Y2YBTS, 2026-12-16: "does not
    // move while he is on that letter").
    property int wholeLines: 0
    readonly property var sized: ({
            lines: letter.wholeLines,
            more: letter.standing ? 1 : 0,
            pad: 2 * letter.room,
            pitch: letter.pitch,
            least: letter.least
        })
    // What led to it as it's drawn: whole where it fits its lines, else
    // cut at the last whole word that does, an ellipsis after it, never
    // mid-word (fit). Its words whole are then a Return away, where they
    // were written, and in the drawer of the row saying what it is.
    property string shown: ""
    readonly property bool cut: told && shown !== whole
    readonly property int lines: (told ? Math.max(1, words.lineCount) : 0) + (standing ? 1 : 0)
    // How tall it stands: nothing, with nothing to say.
    readonly property real tall: lines === 0 ? 0 : 2 * room + lines * pitch
    // What it draws, for the launcher's report.
    readonly property var drawn: ({
            led: letter.told ? words.text : "",
            lines: letter.told ? words.lineCount : 0,
            whole: letter.wholeLines,
            cut: letter.cut,
            stands: letter.standing ? stood.text : "",
            when: letter.standing ? since.text : ""
        })

    implicitHeight: tall

    // Fits what led to it to its lines, by laying each cut it tries in a
    // text the size of the one drawn, which breaks lines as that does:
    // the whole, then the most whole words that stand in `most` lines
    // with an ellipsis after them (Reading.js's mostFitting, which asks
    // few of them). It says whether it cut to the pile that gave it its
    // words (`cuts`).
    function fit() {
        const fits = text => {
            probe.text = text;
            return probe.lineCount <= letter.most;
        };
        probe.text = whole;
        wholeLines = told ? probe.lineCount : 0;
        const parts = whole.split(" ");
        const cutTo = count => Reading.cutAt(parts, count, "\u2026");
        shown = !told || fits(whole) ? whole
            : cutTo(Reading.mostFitting(parts.length - 1, count => fits(cutTo(count))));
        probe.text = "";
        says?.cuts?.(cut);
    }
    onWholeChanged: fit()
    onMostChanged: fit()
    onSaysChanged: fit()
    Component.onCompleted: fit()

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
        onWidthChanged: letter.fit()
        visible: letter.told
        text: letter.shown
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        maximumLineCount: letter.most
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

    // The text a cut is tried in, set as the one drawn and as wide, and
    // never seen.
    Text {
        id: probe
        visible: false
        width: words.width
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        lineHeight: letter.pitch
        lineHeightMode: Text.FixedHeight
        font: words.font
        onFontChanged: letter.fit()
    }

    // How it stands, a line under its words on their column, and since
    // when at the far end on the same baseline, as a row's note is: the
    // one gives way to the other, which says a time and is never cut.
    Text {
        id: stood
        objectName: "letterStands"
        x: words.x
        y: letter.room + (letter.told ? Math.max(1, words.lineCount) : 0) * letter.pitch
            + letter.base - baselineOffset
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
