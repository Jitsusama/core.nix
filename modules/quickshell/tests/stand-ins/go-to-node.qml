pragma ComponentBehavior: Bound
// Stands in for the machine's node, over the daemon interface, for the
// cases of Go To (modules/quickshell/checks/sessions.nix's goToCase, which
// copies it beside them as GoToNode.qml): it holds the sessions a case
// gives it, each with no window here, and answers as ../go-to-cases.js says
// a node does; a case tells the shell's watch of them a change by `tell`.
import Quickshell
import Quickshell.Io
import QtQuick
import "go-to-cases.js" as GoToCases

SocketServer {
    id: node

    // The sessions' records, as the node tells of them.
    property var sessions: []
    // The shell's watch of them, as it was asked: { id, socket }.
    property var watch: null
    // Each steer it was asked, as «ADDRESS ACT», in the order asked.
    property var steers: []
    // What it tells the shell's watch once it has answered a steer of the
    // cell at an address, by that address: on the line that asked, so
    // the shell hears it after the steer's answer and never before.
    property var after: ({})
    // What it tells that watch ahead of the steer's answer, likewise, as
    // a node that tells of a cell running before it answers its wake.
    property var before: ({})
    function tell(change) {
        watch.socket.write(`${JSON.stringify(Object.assign({ id: watch.id }, change))}\n`);
        watch.socket.flush();
    }

    active: true
    path: `${Quickshell.env("XDG_RUNTIME_DIR")}/mycelium/harbour.sock`
    handler: Socket {
        id: asked
        parser: SplitParser {
            onRead: line => {
                const ask = JSON.parse(line);
                if (ask.ask === "steer")
                    node.steers = node.steers.concat([`${ask.address} ${ask.steer?.act}`]);
                if (ask.ask === "watch" && ask.kind === "session")
                    node.watch = { id: ask.id, socket: asked };
                const answer = GoToCases.answered(ask, node.sessions);
                if (ask.ask === "steer" && node.before[ask.address] !== undefined)
                    asked.write(`${JSON.stringify(Object.assign({ id: node.watch.id },
                        node.before[ask.address]))}\n`);
                asked.write(`${JSON.stringify(answer)}\n`);
                if (ask.ask === "steer" && node.after[ask.address] !== undefined)
                    asked.write(`${JSON.stringify(Object.assign({ id: node.watch.id },
                        node.after[ask.address]))}\n`);
                asked.flush();
            }
        }
    }
}
