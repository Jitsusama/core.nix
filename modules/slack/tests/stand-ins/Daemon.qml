// Slack's daemon, for tests/read-there.qml and tests/search.qml: what it
// holds is what the case says through SlackSays, always answering and
// Slack signed in, and each change is heard with the keys it changed and
// let go, as the shell's Daemon.qml serves a daemon's records, and what a
// line kept is told as it tells it. An ask is kept in SlackSays with what
// takes its answer, for the case to answer when it likes.
import qs
import QtQuick
import "Hearing.js" as Hearing

QtObject {
    id: daemon

    required property string socket
    required property var kind
    property bool keptThroughGap: true
    readonly property string state: "answering"
    readonly property var sources: ({ slack: "answering" })
    readonly property var held: SlackSays.held
    readonly property int revision: SlackSays.revision

    signal heard(var changed, var gone)

    function ask(request, answer) {
        SlackSays.asks.push({ request: request, answer: answer });
    }

    function telling(tell) {
        return Hearing.telling("slack-unreads", Date.now, tell);
    }

    Component.onCompleted: SlackSays.heard.connect((changed, gone) => daemon.heard(changed, gone))
}
