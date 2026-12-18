// A pixel drawing that changes, as the margin's cat and her puppy do at
// each drawing of a walk: its runs of one shade, each a rectangle
// (Pixels.toned), with the last few drawings it showed kept laid and only
// the one it shows now visible. A Repeater whose model is the runs lets go
// every rectangle and makes them all again at each change, about 250 of
// them for a drawing of her walk and eight drawings to a stride: half of
// the shell's own thread inside a walk (Joel's laptop, 2026-12-18, a key
// chord 55 ms late), and 8 ms a change against 0.04 kept (measured in Qt's
// engine over her eight walking drawings). So a drawing is laid once, in a
// place of its own, and shown again from there for as long as it's among
// the last Pixels.KEPT shown. Drawings are told apart by their rows' text,
// since a turned drawing is a new array each time it's turned.
pragma ComponentBehavior: Bound
import QtQuick
import "Pixels.js" as Pixels

Item {
    id: cells

    // The drawing's rows, top to bottom, each a string with a letter for
    // each pixel's shade and . for clear; each shade's colour by its
    // letter, and the colour of a letter `tones` doesn't name; and a
    // cell's side.
    required property var rows
    required property var tones
    required property color other
    required property real cell

    // How many times a place was laid, which a drawing shown again from
    // its place leaves as it was.
    property int laid: 0
    // The place shown, each place's rows, and by name and by the turn it
    // was last shown, which the two lists say only to show().
    property int shows: 0
    property var held: []
    readonly property var none: []
    readonly property var keys: []
    readonly property var used: []
    property int turn: 0

    onRowsChanged: show()
    Component.onCompleted: show()

    // Shows `rows` from the place that holds it, laying it in one that
    // gives way where none does (Pixels.kept).
    function show(): void {
        const key = rows.join("\n");
        const at = Pixels.kept(keys, used, key);
        if (keys[at] !== key) {
            const now = held.slice();
            now[at] = rows;
            keys[at] = key;
            held = now;
            laid += 1;
        }
        turn += 1;
        used[at] = turn;
        shows = at;
    }

    Repeater {
        model: Pixels.KEPT

        Item {
            id: place

            required property int index
            // Its drawing, the same array for as long as it holds it, so
            // another place laid again leaves this one's rectangles be.
            readonly property var rows: cells.held[index] ?? cells.none

            visible: index === cells.shows

            Repeater {
                model: Pixels.toned(place.rows)

                Rectangle {
                    required property var modelData

                    x: modelData.x * cells.cell
                    y: modelData.y * cells.cell
                    width: modelData.across * cells.cell
                    height: cells.cell
                    antialiasing: false
                    color: cells.tones[modelData.tone] ?? cells.other
                }
            }
        }
    }
}
