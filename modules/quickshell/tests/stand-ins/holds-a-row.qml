// A source that holds a row of its own becoming for minutes, as a quest
// being carried home holds its session's until the node answers: asked over
// its own ipc, it holds one from then until it's asked to let it go, for
// the case of an opening begun while an act's hold stands
// (opening-on-niri-test.py).
import Quickshell.Io
import QtQuick

Provider {
    id: provider

    IpcHandler {
        target: "holds-a-row"

        function hold(): void {
            provider.becomes("held:row", null, "a row", "hold",
                { done: () => false, within: 600000 });
        }

        function letGo(): void {
            provider.launcher?.letGo(["held:row"]);
        }
    }
}
