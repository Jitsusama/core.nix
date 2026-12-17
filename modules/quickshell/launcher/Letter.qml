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
    // Which of its lines, as its source begins them, stand half a line
    // under the one before. And how far a hung line's wrapped lines are
    // set in, a rung, so an option doesn't blur into the next (E6N55C,
    // 2026-12-16: "a wrapped one hung by two cells so it doesn't blur
    // into the next; no mark"); which are hung, `says.hung` tells (fit).
    readonly property var apart: says?.apart ?? []
    readonly property real hang: Theme.space.rung.items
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
    // all with the half lines that part what its session said apart, a
    // line's pitch and the fewest lines it's ever cut to. None of
    // them follows the height the card then takes, so the card's height
    // is settled once as a letter opens (Y2YBTS, 2026-12-16: "does not
    // move while he is on that letter").
    property int wholeLines: 0
    readonly property var sized: ({
            lines: letter.wholeLines,
            more: letter.standing ? 1 : 0,
            pad: (2 + letter.apart.filter(stands => stands === true).length) * letter.room,
            pitch: letter.pitch,
            least: letter.least
        })
    // What led to it as it's drawn: whole where it fits its lines, else
    // cut at the last whole word that does, an ellipsis after it, never
    // mid-word (fit). Its words whole are then a Return away, where they
    // were written, and in the drawer of the row saying what it is.
    property string shown: ""
    readonly property bool cut: told && shown !== whole
    // The lines its source begins, as they're drawn: what each says,
    // whether it's hung, the line of the head it starts on (`from`), how
    // many it takes and how many half lines stand over it (fit).
    property var begun: []
    readonly property int ledLines: begun.reduce((sum, line) => sum + line.lines, 0)
    // The half lines among those drawn.
    readonly property real gap: begun.length === 0 ? 0 : begun[begun.length - 1].over * room
    readonly property int lines: (told ? Math.max(1, ledLines) : 0) + (standing ? 1 : 0)
    // How tall it stands: nothing, with nothing to say.
    readonly property real tall: lines === 0 ? 0 : 2 * room + lines * pitch + gap
    // What it draws, for the launcher's report.
    readonly property var drawn: ({
            led: letter.told ? letter.shown : "",
            lines: letter.told ? Math.max(1, letter.ledLines) : 0,
            whole: letter.wholeLines,
            cut: letter.cut,
            stands: letter.standing ? stood.text : "",
            when: letter.standing ? since.text : ""
        })

    implicitHeight: tall

    // Fits what led to it to its lines, by laying each cut it tries in a
    // text the size of those drawn, which breaks lines as they do, a
    // line its source begins at a time: the whole, then the most whole
    // words that stand in `most` lines with an ellipsis after them
    // (Reading.js's mostFitting, which asks few of them). It says
    // whether it cut to the pile that gave it its words (`cuts`). The
    // last lines its source says it keeps (`says.keeps`) are never cut:
    // the words over them are, as the line saying he answered this ask
    // before stays under whatever is left of what led to it.
    function fit() {
        // Read from what it says and not from the properties above, which
        // may not have followed a change of it yet when this runs.
        const hung = says?.hung ?? [];
        const parted = says?.apart ?? [];
        const source = whole.split("\n");
        const keeps = Math.min(source.length, Math.max(0, Number(says?.keeps ?? 0)));
        const tail = source.slice(source.length - keeps);
        const laid = text => {
            let from = 0;
            let over = 0;
            const all = text.split("\n");
            return all.map((said, row) => {
                // A kept line is its source's, wherever the cut over it left it.
                const at = row >= all.length - keeps ? source.length - (all.length - row) : row;
                probe.hung = hung[at] === true;
                probe.text = "";
                probe.text = said;
                over += parted[at] === true ? 1 : 0;
                const line = { said, from, over, hung: probe.hung,
                    lines: Math.max(1, probe.lineCount) };
                from += line.lines;
                return line;
            });
        };
        const taken = text => laid(text).reduce((sum, line) => sum + line.lines, 0);
        wholeLines = told ? taken(whole) : 0;
        const parts = source.slice(0, source.length - keeps).join("\n").split(" ");
        const cutTo = count => [Reading.cutAt(parts, count, "\u2026")].concat(tail)
            .filter(line => line !== "").join("\n");
        shown = !told || wholeLines <= most ? whole
            : cutTo(Reading.mostFitting(parts.length - 1, count => taken(cutTo(count)) <= most));
        begun = told ? laid(shown) : [];
        probe.text = "";
        says?.cuts?.(cut);
    }
    // Sets a hung line's wrapped lines in, each as it's laid.
    function hangs(laid) {
        laid.x += hang;
        laid.width -= hang;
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
        text: letter.begun[0]?.said ?? ""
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

    // The lines its source begins under the first, each on the line of
    // the head it starts on, lower by the half lines that stand over it,
    // a hung one's wrapped lines set in.
    Repeater {
        model: letter.told ? letter.begun.slice(1) : []

        Text {
            id: line
            required property var modelData
            x: words.x
            y: letter.room + modelData.from * letter.pitch + modelData.over * letter.room
                + letter.base - baselineOffset
            width: words.width
            text: modelData.said
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            lineHeight: letter.pitch
            lineHeightMode: Text.FixedHeight
            color: words.color
            font: words.font
            onLineLaidOut: laid => {
                if (line.modelData.hung && laid.number > 0)
                    letter.hangs(laid);
            }
        }
    }

    // The text a cut is tried in, set as the ones drawn and as wide, and
    // never seen.
    Text {
        id: probe
        // Whether the line it tries is a hung one.
        property bool hung: false
        onLineLaidOut: laid => {
            if (probe.hung && laid.number > 0)
                letter.hangs(laid);
        }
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
        y: letter.room + (letter.told ? Math.max(1, letter.ledLines) : 0) * letter.pitch
            + letter.gap + letter.base - baselineOffset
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
