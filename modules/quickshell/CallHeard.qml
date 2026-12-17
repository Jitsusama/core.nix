pragma Singleton
// Whether a call is on on this machine, as the account's calls-heard keeps
// it in a file in the runtime directory (modules/calls' heard.rs): "on" or
// "off", written when it changes and again every two seconds, so a reader
// can tell a keeper that's stopped from one with nothing new to say. The
// arrival line reads it to leave a notice waiting for a call's end
// (NoticeLine.qml), since a card over a call takes Joel from the people
// in it (2026-12-15: "silence the bell in calls for sure").
//
// It's followed as it's written rather than asked for as a notice comes:
// the calls program takes about two seconds to answer at his desk, and a
// card held that long would show late every time, call or none. It hears
// this machine's calls alone, where that program asks his other machines
// too.
//
// A file unwritten for `lasts` is stale and says nothing, so no call is
// on: a keeper that died in a call shows his notices again rather than
// holding them for good. One read as the shell starts is taken as written
// then, since the shell can't ask how old it is, so a file left by a
// keeper already stopped holds for that long once.
import Quickshell
import Quickshell.Io
import QtQuick
import "NoticeLine.js" as Line

Singleton {
    id: root

    // What the file last said, or "" where it's never been read.
    property string said: ""
    // Whether it's gone unwritten too long to say anything.
    property bool stale: true
    readonly property bool on: Line.calling(said, stale)
    // How long a write stands, in milliseconds: five of the keeper's, as
    // the shaper reads the same file (modules/shaper's CALL_FRESH).
    readonly property int lasts: 10000

    FileView {
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/calls-heard`
        printErrors: false
        watchChanges: true
        onFileChanged: reload()
        onLoaded: {
            root.said = text();
            root.stale = false;
            fresh.restart();
        }
        onLoadFailed: root.said = ""
    }

    Timer {
        id: fresh
        interval: root.lasts
        onTriggered: root.stale = true
    }
}
