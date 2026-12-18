// The sign of a copy a session made to his clipboard (CopySign.qml), drawn
// for its moment where his passing things go by: at the bottom centre, in a
// meter's frame (docs/design.md, Shape and Kinds), the copy's mark and one
// line, "Night Watch copied 1,234 bytes to the clipboard". It is no card
// over his windows and no notice (Joel, 2026-12-14: "i really don't like
// large popups with notices taking up my screen so much"): it takes no
// keys and no pointer, makes no sound, and goes by itself four seconds
// after niri first shows a frame of it (Moment.qml), long enough to read a
// session's name and a count. A copy made while it shows takes its place
// and begins a moment of its own: its four seconds run from the first
// frame niri shows of the new line, not from one of the line before it.
//
// It stands one frame above where a meter stands, itself above dictation's
// frame (Meters.qml), so the three never overlap and a level changing
// under it moves nothing (docs/design.md, The Ladder). It is as wide as
// its line, and never wider than the launcher's card: a name too long for
// that ends in an ellipsis, the count and the clipboard said whole. Its
// layer is the notices', which niri keeps out of screen shares and its own
// screenshots (modules/niri's config.kdl).
import qs
import Quickshell
import Quickshell.Wayland
import QtQuick

PanelWindow {
    id: sign

    Counted { name: "copy-sign" }

    // What it shows, as CopySign.qml holds it, or null while none is up.
    readonly property var line: CopySign.line
    // As wide as the launcher's card at its widest (Launcher.qml's width).
    readonly property int most: 680
    // The widest it stands: that, or what a narrow screen leaves inside a
    // frame's distance from each edge.
    readonly property real widest: Math.min(most,
        (sign.screen?.width ?? most) - 2 * Theme.space.rung.screen)
    // What the name may take of that: the rest of the line is said whole.
    readonly property real nameRoom: Math.max(0, widest - 2 * Theme.space.rung.inset
        - glyphInk.tightBoundingRect.width - Theme.space.rung.mark - restInk.advanceWidth)
    // The line as drawn, the name cut to its room.
    readonly property string words: sign.line === null ? "" : cut.elidedText + sign.line.rest

    visible: sign.line !== null

    // The newest frame begun as the sign that's up took the line, as
    // FramePresentation counts them: only a later one shows it. A frame is
    // counted as its drawing begins, after it took what it draws, so one
    // that had taken the line before and was yet to begin counts as later
    // though it drew the sign before; the new line's frame follows it.
    property int after: 0

    // Its moment begins as niri says it showed a frame of it, asked again
    // for one drawn while it couldn't be shown; where the compositor never
    // tells, at the frame Qt hands it, as a meter's does (Meter.qml). A
    // frame begun before this sign took the line was of the sign before.
    FramePresentation.onPresented: frame => {
        if (CopySign.ownFrame(frame, sign.after))
            sign.shownBy("presented");
    }
    FramePresentation.onDiscarded: {
        if (sign.visible && !moment.seen)
            sign.FramePresentation.ask();
    }

    Connections {
        target: sign.FramePresentation.available ? null : card.Window.window

        function onFrameSwapped() {
            sign.shownBy("swapped");
        }
    }

    // Which frame began its moment, niri's presented or Qt's swapped, said
    // with it so a check on niri knows the four seconds began at niri's.
    // Cleared as it hides and as another sign takes the line, so a later
    // sign never says an earlier one's.
    property string seenBy: ""

    function shownBy(frame) {
        if (!moment.seen)
            seenBy = frame;
        moment.shown();
    }

    // How many signs have been put up (CopySign.qml). A sign takes the
    // line, the first as it shows or another copy's while one does, and
    // its moment begins afresh: no frame of it has been seen, so one is
    // asked for.
    readonly property int raised: CopySign.raised
    onRaisedChanged: {
        seenBy = "";
        after = sign.FramePresentation.framesBegun;
        moment.afresh();
        sign.FramePresentation.ask();
        reported.changed();
    }

    Moment {
        id: moment
        showing: sign.visible
        lasts: 4000
        onShowingChanged: {
            if (!showing)
                sign.seenBy = "";
        }
        // Said to a check on niri as its moment first begins, with which
        // frame began it, and as it's spent, with what spent it: its four
        // seconds from that frame, or its most (Meter.qml says the same of
        // a meter).
        onSeenChanged: {
            if (!seen)
                return;
            Report.say(`seen copy-sign ${sign.seenBy}`);
            CopySign.frameSeen();
        }
        // Whether it went seen is CopySign's to say, which each sign's
        // frame is said to.
        onSpent: (wasSeen, lasted) => {
            Report.say(`spent copy-sign ${lasted ? "in its moment" : "at its most"}`);
            CopySign.spent();
        }
    }

    anchors.bottom: true
    implicitWidth: card.width + 2 * Theme.floating.reach
    // A floating frame's distance from the screen's edge, below it, then
    // what a meter stands above and a meter's own frame, which is as tall
    // as this one, with the space between frames that belong together.
    implicitHeight: 2 * card.height + Theme.space.rung.frames + Theme.space.rung.screen
        + Meters.under + Theme.floating.reach
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"
    // Nothing to click: the pointer reaches what's under it.
    mask: Region {}
    BackgroundEffect.blurRegion: card.area
    WlrLayershell.layer: WlrLayer.Overlay
    // Never the keys, so a copy can't take a word he's typing.
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    WlrLayershell.namespace: "notifications"

    Reported {
        id: reported
        name: "copy-sign"
    }

    // The line's face, to measure its ink by: the mark's, the words' and a
    // capital's, since the room round the line is measured to the ink, as
    // a meter's is (Meter.qml).
    FontMetrics {
        id: ink
        font.family: Theme.level.note.family
        font.pointSize: Theme.level.note.pointSize
    }
    TextMetrics {
        id: capitalInk
        font: ink.font
        text: "H"
    }
    TextMetrics {
        id: glyphInk
        font: ink.font
        text: Theme.glyph.copy
    }
    TextMetrics {
        id: restInk
        font: ink.font
        text: sign.line?.rest ?? ""
    }
    TextMetrics {
        id: cut
        font: ink.font
        text: sign.line?.name ?? ""
        elide: Qt.ElideRight
        elideWidth: sign.nameRoom
    }
    TextMetrics {
        id: wordsInk
        font: ink.font
        text: sign.words
    }

    Floating {
        id: card
        x: Theme.floating.reach
        y: Theme.floating.reach
        // The frame's inset after the words' last ink, on whole pixels.
        width: Math.ceil(said.x + row.words.x + row.words.width + Theme.space.rung.inset)
            + 2 * Theme.border

        // One line at Note, the frame's inset from its ink on every side:
        // above the capitals, below the baseline, before the mark and after
        // the words, the mark a mark from its words.
        Item {
            id: row
            readonly property rect capital: capitalInk.tightBoundingRect
            readonly property rect glyph: glyphInk.tightBoundingRect
            readonly property rect words: wordsInk.tightBoundingRect
            // Its baseline and its height are a meter's (Meter.qml): the
            // capitals centred in a line a whole number of pixels tall.
            readonly property real rests: (height + capital.height) / 2

            width: parent.width
            height: 2 * Theme.space.rung.inset + Math.round(capital.height)

            Text {
                id: mark
                x: Theme.space.rung.inset - row.glyph.x
                y: row.rests - baselineOffset
                text: Theme.glyph.copy
                color: Theme.machine
                font: ink.font
            }

            Text {
                id: said
                x: mark.x + row.glyph.x + row.glyph.width + Theme.space.rung.mark - row.words.x
                y: row.rests - baselineOffset
                text: sign.words
                textFormat: Text.PlainText
                color: Theme.text
                font: ink.font
            }
        }
    }
}
