// The shell's word on whether Joel is away, alone, from the account's own
// file beside it, for a check that starts it on a real niri
// (modules/quickshell/tests/away-starts-as-it-ended-on-niri.sh) rather than
// in a machine. It says when two seconds have passed with no key, a second
// after Away's own first look, so the check reads the mark once that look
// is done however slow the builder, and waits on no time of its own.
//
// It also stands in for what keeps a screen awake, as a video or a call
// does: a surface that holds Wayland's idle inhibitor once the check asks
// (`hold`), and a line once the compositor counts it with no key come.
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import QtQuick

ShellRoot {
    id: root

    // Away is made at its first use, so the root names it as the shell starts.
    readonly property bool away: Away.now
    // Whether the check has asked for the screen to be kept awake.
    property bool holding: false

    IdleMonitor {
        timeout: 2
        onIsIdleChanged: {
            if (isIdle) {
                console.info("away check: two seconds with no key");
            }
        }
    }

    // The surface that keeps the screen awake: niri counts an inhibitor
    // only for a surface it draws, so it is there from the start and only
    // the inhibitor comes at the asking.
    PanelWindow {
        id: awake
        anchors.top: true
        anchors.left: true
        implicitWidth: 8
        implicitHeight: 8
        exclusionMode: ExclusionMode.Ignore
        color: "black"
    }

    IdleInhibitor {
        window: awake
        enabled: root.holding
    }

    // No key since a second: read of keys alone, whatever keeps the screen.
    IdleMonitor {
        id: keys
        timeout: 1
        respectInhibitors: false
    }

    // The compositor counting the inhibitor is all that ends this reading's
    // idleness while the one of keys alone stays idle.
    IdleMonitor {
        timeout: 1
        respectInhibitors: true
        onIsIdleChanged: {
            if (!isIdle && keys.isIdle && root.holding) {
                console.info("away check: the screen is kept awake, and no key came");
            }
        }
    }

    IpcHandler {
        target: "away-check"

        function hold(): void {
            root.holding = true;
        }

        // Asked once the line above is said: the compositor tells every
        // reading in one go, so by this answer Away has heard it too.
        function word(): string {
            return Away.now ? "away" : "here";
        }
    }
}
