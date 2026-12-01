// pi-verbs and the clipboard daemon, for On the Selection
// (tests/on-selection-keys.qml): one Daemon standing in for both, never
// connected, answering an ask at once with what Ask's case poses, the
// selection as its prompt.
import QtQuick

QtObject {
    property string socket: ""
    property string kind: ""
    property bool connects: false
    property bool live: true
    readonly property var held: ({})
    property var wire: null
    signal told(var answer)
    function ask(said, then) {
        then({ ok: true, system: "Explain.", prompt: said.selection, use: "use-1" });
    }
    function tell(said) {}
    function find(said, then) {}
}
