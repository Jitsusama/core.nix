// Three windows, run as the shell's root on niri by
// tests/still-windows-draw-nothing-as-animations-start-on-niri.sh
// (modules/quickshell/qtdeclarative-animations-wake-only-their-windows.patch):
// one still, one whose square a NumberAnimation moves on the GUI thread,
// and one whose square an XAnimator slides on the render thread, as the
// shell's reading slide does (ReadsOn.qml). Once each has drawn, both
// squares start moving ten times. Each window is named, so Qt's render
// loop names it in every update it asks of it, and the script judges by
// the order of those lines: the still window is asked for nothing by a
// start that reached the patched branch. Nothing here waits on a clock:
// each step goes on when the windows say what it waits for, and only the
// script's timeout ends a run that hangs, the case's last line saying
// which step it hung in. Last, the still window's colour changes, and
// the case ends only once it draws, which shows it's still shown and
// still draws for a change of its own.
import Quickshell
import QtQuick

ShellRoot {
    id: root

    // Each window's frames since the shell started.
    property int stillDrawn: 0
    property int movingDrawn: 0
    property int slidingDrawn: 0
    // Each window's frames as the latest step began.
    property int stillBefore: 0
    property int movingBefore: 0
    property int slidingBefore: 0
    property int starts: 0
    readonly property int startsAsked: 10
    // Where the case is: "settling" until each window has drawn once,
    // "moving" while a start's squares move, "resting" from their stop
    // until each moving window draws its own change, "starting" between
    // starts, then "hearing" until the still window draws its colour.
    property string phase: "settling"
    // How many frames each moving window draws while its square moves
    // before the case stops it. The first may be the NumberAnimation's
    // `from` written on the GUI thread, so only the second shows the
    // start's ticks reached its window.
    readonly property int framesMoving: 2

    // Qt's render loop says a window as its class, address and name, so a
    // named window is the one a line asks of. Quickshell gives the window
    // only once the item is in it.
    function nameWindow(window: QtObject, called: string): void {
        if (window)
            window.objectName = called;
    }

    // What each step waits for, heard each time a window draws.
    function drew(): void {
        const moved = root.movingDrawn - root.movingBefore;
        const slid = root.slidingDrawn - root.slidingBefore;
        if (root.phase === "settling") {
            if (root.stillDrawn > 0 && root.movingDrawn > 0 && root.slidingDrawn > 0) {
                root.phase = "starting";
                root.stillBefore = root.stillDrawn;
                Qt.callLater(root.startNext);
            }
        } else if (root.phase === "moving") {
            if (moved >= root.framesMoving && slid >= root.framesMoving) {
                root.rest(moved, slid);
            }
        } else if (root.phase === "resting") {
            if (moved > 0 && slid > 0) {
                root.phase = "starting";
                Qt.callLater(root.startNext);
            }
        } else if (root.phase === "hearing") {
            if (root.stillDrawn > root.stillBefore) {
                root.phase = "heard";
                Qt.callLater(() => Qt.exit(0));
            }
        }
    }

    // Stops both squares, so the animation driver stops before the next
    // start and hears it as animations starting again, and changes each
    // square's colour: a change of its own each moving window draws, which
    // says the stop has reached it before the next start begins.
    function rest(moved: int, slid: int): void {
        console.log(`Start ${root.starts} (moving ${moved}, sliding ${slid}) drew.`);
        root.phase = "resting";
        moving.stop();
        sliding.stop();
        root.movingBefore = root.movingDrawn;
        root.slidingBefore = root.slidingDrawn;
        const colour = root.starts % 2 === 1 ? "grey" : "white";
        square.color = colour;
        slider.color = colour;
    }

    // Each start says so before it starts the squares, so the script can
    // tell which of Qt's lines came in which of the case's starts; the
    // script matches that line's wording and the count's, "Over N starts".
    function startNext(): void {
        if (root.starts === root.startsAsked) {
            root.counted();
            return;
        }
        root.starts += 1;
        console.log(`The case starts its squares moving, start ${root.starts}.`);
        root.phase = "moving";
        root.movingBefore = root.movingDrawn;
        root.slidingBefore = root.slidingDrawn;
        moving.restart();
        sliding.to = slider.x < 90 ? 180 : 0;
        sliding.restart();
    }

    // The still window's frames are said, not judged: a frame can come of
    // niri showing it again, which says nothing of what a start asked.
    function counted(): void {
        const still = root.stillDrawn - root.stillBefore;
        console.log(`Over ${root.starts} starts the still window drew ${still} frames; `
            + `since the shell started, the moving one drew ${root.movingDrawn} `
            + `and the sliding one ${root.slidingDrawn}.`);
        root.stillBefore = root.stillDrawn;
        root.phase = "hearing";
        console.log("The case changes the still window's colour.");
        stillWindow.color = "white";
    }

    PanelWindow {
        id: stillWindow

        anchors {
            top: true
            left: true
        }
        implicitWidth: 200
        implicitHeight: 100
        color: "black"

        Item {
            id: stillCounted

            readonly property QtObject shownIn: Window.window

            onShownInChanged: root.nameWindow(shownIn, "still")
            Component.onCompleted: root.nameWindow(shownIn, "still")

            Connections {
                target: stillCounted.Window.window

                function onFrameSwapped() {
                    root.stillDrawn += 1;
                    root.drew();
                }
            }
        }
    }

    PanelWindow {
        anchors {
            top: true
            right: true
        }
        implicitWidth: 200
        implicitHeight: 100
        color: "black"

        Rectangle {
            id: square

            readonly property QtObject shownIn: Window.window

            width: 20
            height: 20
            color: "white"
            onShownInChanged: root.nameWindow(shownIn, "moving")
            Component.onCompleted: root.nameWindow(shownIn, "moving")

            Connections {
                target: square.Window.window

                function onFrameSwapped() {
                    root.movingDrawn += 1;
                    root.drew();
                }
            }

            // It runs until the case stops it, once its window has drawn
            // framesMoving frames, rather than for a time of its own.
            NumberAnimation {
                id: moving

                target: square
                property: "x"
                from: 0
                to: 180
                duration: 250
                loops: Animation.Infinite
            }
        }
    }

    PanelWindow {
        anchors {
            bottom: true
            left: true
        }
        implicitWidth: 200
        implicitHeight: 100
        color: "black"

        Rectangle {
            id: slider

            readonly property QtObject shownIn: Window.window

            width: 20
            height: 20
            color: "white"
            onShownInChanged: root.nameWindow(shownIn, "sliding")
            Component.onCompleted: root.nameWindow(shownIn, "sliding")

            Connections {
                target: slider.Window.window

                function onFrameSwapped() {
                    root.slidingDrawn += 1;
                    root.drew();
                }
            }

            // No `from`, as ReadsOn.qml's slide back has none, so starting
            // it changes nothing on the GUI thread: only the animator's own
            // sync asks its window for a frame. It runs until the case
            // stops it, as the NumberAnimation does.
            XAnimator {
                id: sliding

                target: slider
                duration: 250
                loops: Animation.Infinite
            }
        }
    }
}
