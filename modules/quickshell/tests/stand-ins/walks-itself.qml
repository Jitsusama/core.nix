// A source that walks the launcher somewhere by itself, as Sound does to a
// stream it has moved: asked over its own ipc, it goes to Machine with no
// key, click or place entered before it, for the case of a walk begun while
// a kept opening's sources still wait to wake (opening-on-niri-test.py).
import Quickshell.Io
import QtQuick

Provider {
    id: provider

    IpcHandler {
        target: "walks-itself"

        function walk(): void {
            provider.launcher?.goTo({
                trail: ["category:computer"],
                spot: ""
            });
        }
    }
}
