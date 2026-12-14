pragma ComponentBehavior: Bound
// Stands in for the machine's node, over the daemon interface, for the
// cases of Go To (modules/quickshell/checks/sessions.nix's goToCase, which
// copies it beside them as GoToNode.qml): it holds the sessions a case
// gives it, each with no window here, and answers as ../go-to-cases.js says
// a node does.
import Quickshell
import Quickshell.Io
import QtQuick
import "go-to-cases.js" as GoToCases

SocketServer {
    id: node

    // The sessions' records, as the node tells of them.
    property var sessions: []

    active: true
    path: `${Quickshell.env("XDG_RUNTIME_DIR")}/mycelium/harbour.sock`
    handler: Socket {
        id: asked
        parser: SplitParser {
            onRead: line => {
                const answer = GoToCases.answered(JSON.parse(line), node.sessions);
                asked.write(`${JSON.stringify(answer)}\n`);
                asked.flush();
            }
        }
    }
}
