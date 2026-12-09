// The shell's word on whether Joel is away, alone, from the account's own
// file beside it, for a check that starts it on a real niri
// (modules/quickshell/tests/away-starts-as-it-ended-on-niri.sh) rather than
// in a machine. It says when two seconds have passed with no key, a second
// after Away's own first look, so the check reads the mark once that look
// is done however slow the builder, and waits on no time of its own.
import Quickshell
import Quickshell.Wayland
import QtQuick

ShellRoot {
    // Away is made at its first use, so the root names it as the shell starts.
    readonly property bool away: Away.now

    IdleMonitor {
        timeout: 2
        onIsIdleChanged: {
            if (isIdle) {
                console.info("away check: two seconds with no key");
            }
        }
    }
}
