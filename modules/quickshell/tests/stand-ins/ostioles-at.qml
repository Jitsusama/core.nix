pragma ComponentBehavior: Bound
// Stands in for the one address every ostiole that runs answers at
// (modules/portal/contract, The One Address), over the daemon interface,
// for the case of the ostiole his Reopen Them All ends in
// (modules/quickshell/tests/sessions-reopen-asks-ostioles.qml, whose check
// copies it beside the case as OstiolesAt.qml): it lists the windows a
// case gives it, as that page's `window` records, and can keep an answer
// back until the case lets it go, as a daemon slow to answer would, answer
// an error in a list's place, as one that doesn't take the ask would, and
// drop the connection it was greeted on, as one starting again does.
import Quickshell
import Quickshell.Io
import QtQuick

SocketServer {
    id: at

    // The windows it lists, each a `window` record of the contract's.
    property var windows: []
    // Whether a list asked now is kept back until `answers` is called.
    property bool keeps: false
    // Each list kept back: { id, socket }.
    property var kept: []
    // How many lists it was asked, and how often it was greeted.
    property int lists: 0
    property int greeted: 0
    // The code of the error a list asked now is answered, "" for a list.
    property string refuses: ""
    // The connection greeted last, null once dropped.
    property var link: null

    function listed(id, socket) {
        const answer = at.refuses === "" ? { id, records: at.windows }
            : { id, error: { code: at.refuses, message: "not taken here" } };
        socket.write(`${JSON.stringify(answer)}\n`);
        socket.flush();
    }
    // Drops the connection greeted last, and with it each list kept back
    // on it; the address stays, so the shell that asked connects again.
    function drops() {
        kept = [];
        if (link !== null)
            link.connected = false;
        link = null;
    }
    // Answers every list kept back, with the windows listed by now.
    function answers() {
        const due = kept;
        kept = [];
        for (const one of due)
            listed(one.id, one.socket);
    }

    path: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/ostioles.sock`
    handler: Socket {
        id: asked

        parser: SplitParser {
            onRead: line => {
                const ask = JSON.parse(line);
                if (ask.ask === "hello") {
                    at.link = asked;
                    at.greeted += 1;
                    asked.write(`${JSON.stringify({ id: ask.id, version: 1,
                        domain: "ostioles", state: "answering" })}\n`);
                    asked.flush();
                } else if (ask.ask === "list" && ask.kind === "window") {
                    at.lists += 1;
                    if (at.keeps)
                        at.kept = at.kept.concat([{ id: ask.id, socket: asked }]);
                    else
                        at.listed(ask.id, asked);
                }
            }
        }
    }
}
