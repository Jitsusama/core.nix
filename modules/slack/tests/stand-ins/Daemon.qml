// Slack's daemon, for tests/read-there.qml: what it holds is what the
// case says through SlackSays, always answering, and each change is heard
// with the keys it changed and let go, as the shell's Daemon.qml serves a
// daemon's records, and what a line kept is told as it tells it.
import qs
import QtQuick
import "Hearing.js" as Hearing

QtObject {
    id: daemon

    required property string socket
    required property var kind
    property bool keptThroughGap: true
    readonly property string state: "answering"
    readonly property var held: SlackSays.held
    readonly property int revision: SlackSays.revision

    signal heard(var changed, var gone)

    function telling(tell) {
        return Hearing.telling("slack-unreads", Date.now, tell);
    }

    Component.onCompleted: SlackSays.heard.connect((changed, gone) => daemon.heard(changed, gone))
}
