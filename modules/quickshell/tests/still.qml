// The shell's word on how long Joel's keys have been still, alone, from the
// account's own file beside it, for a check that starts it on a real niri
// (modules/quickshell/tests/still-starts-as-it-ended-on-niri.sh) rather than
// in a machine. It says whether the hour is gone as it starts and each time
// that changes, which Still's own look does before it says how it ended, so
// the check reads the last of these once that look is said and waits on no
// time of its own. It says too when two seconds have passed with no key, a
// second after a look would have been, for a start that owes none.
import Quickshell
import Quickshell.Wayland
import QtQuick

ShellRoot {
    id: root

    // Still is made at its first use, so the root names it as the shell starts.
    readonly property bool gone: Still.gone
    onGoneChanged: say()
    Component.onCompleted: say()

    function say(): void {
        console.info(`still check: the hour is ${root.gone ? "gone" : "not gone"}`);
    }

    IdleMonitor {
        timeout: 2
        onIsIdleChanged: {
            if (isIdle) {
                console.info("still check: two seconds with no key");
            }
        }
    }
}
