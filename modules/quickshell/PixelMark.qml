// A pixel drawing of the theme's (jitsusama.theme.marks' `pixels`) where a
// row's glyph would stand: the empty places' cat, on the launcher's line
// saying nothing. She's the margin's cat, in her shades and at her size
// there (Joel, 2026-12-14: "i want to have my kitty cat in higher
// fidelity pixel art, and preferly in a few shades"), so the cat over his
// windows and the one in an empty list are one cat. Each of her pixels is
// a whole number of the screen's and the drawing starts on one, so it's as
// sharp at 1.5 as at 2 (Pixels.js); it's still, so it costs no frame past
// the one its row draws in, and with no rows it's nothing at all.
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Window
import "Pixels.js" as Pixels

Item {
    id: drawing

    // Its rows, top to bottom, each a string with a letter for each pixel's
    // shade (Theme.tone) and . for clear.
    property var rows: []
    // About how tall she sits: seven eighths of the gap between windows, as
    // she does in it (modules/margin-cat/MarginCat.js's STANDS), which at
    // the theme's gap of 32 is two of the screen's pixels to each of hers
    // at 2 and one at 1.5 and at 1.
    readonly property real size: Theme.gap * 7 / 8

    // The window's own ratio, which a fractional scale sets, rather than
    // the screen's, as Hairline.qml reads it: the screen says a whole one.
    readonly property real ratio: Window.window?.devicePixelRatio
        ?? (Screen.devicePixelRatio > 0 ? Screen.devicePixelRatio : 1)
    readonly property int cells: rows.length
    readonly property real cell: Pixels.cell(size, Math.max(1, cells), ratio) / ratio
    // How far its cells are moved to start on the screen's own pixels,
    // found once it's shown, since where its card lies is known only then.
    property point snapped: Qt.point(0, 0)

    width: cells * cell
    height: cells * cell
    onVisibleChanged: Qt.callLater(drawing.snap)
    Component.onCompleted: Qt.callLater(drawing.snap)
    // And again once the card has settled, since it may still be gliding
    // in as the line shows.
    Timer {
        interval: 400
        running: drawing.visible && drawing.cells > 0
        onTriggered: drawing.snap()
    }

    function snap() {
        if (!visible || cells === 0)
            return;
        const at = mapToItem(null, 0, 0);
        snapped = Qt.point(Pixels.snap(at.x, ratio), Pixels.snap(at.y, ratio));
    }

    // Where its first cell starts, in the screen's pixels, for the
    // launcher's report.
    function drawnAt() {
        const at = mapToItem(null, snapped.x, snapped.y);
        return [at.x * ratio, at.y * ratio];
    }

    Repeater {
        model: Pixels.toned(drawing.rows)

        Rectangle {
            required property var modelData

            x: drawing.snapped.x + modelData.x * drawing.cell
            y: drawing.snapped.y + modelData.y * drawing.cell
            width: modelData.across * drawing.cell
            height: drawing.cell
            antialiasing: false
            color: Theme.tone[modelData.tone] ?? Theme.voice
        }
    }
}
