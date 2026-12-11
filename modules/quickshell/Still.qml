pragma Singleton
// How long Joel's keys and pointer have been still, whatever keeps the
// screen awake, for what should hold only while he's gone a good while:
// the want bell is silent once they've been still an hour (his words,
// 2026-12-11: "i am fine if our logic for away gets extended, any time i
// do not interface with the computer for an hour, but then, we need to
// have logic to auto-discover when i am back, and it can't be tied simply
// to agentic use"). His first key or pointer after it says him back, with
// nothing typed to any session. Away.qml's ten minutes heed a window
// asking the compositor to stay awake, and are for what may change his
// screen; this heeds none, since a call or a video left on holds that
// count all night with nobody there.
//
// It says so in $XDG_RUNTIME_DIR/quickshell-still, one JSON line written
// whole by rename at each change and again each minute, for what outside
// the shell asks whether he's at the machine: {"word":"still","since":S,
// "said":N,"locked":L} once ten minutes have passed with no key, S his
// last; or {"word":"here","since":T,"still_from":S,"said":N,"locked":L},
// T his first key after such a stillness and S when it began, both 0 in a
// shell that has seen none. Each time is in milliseconds since 1970. L is
// whether the lock is asked for or up, Lock.qml's `held`, the same word
// the want bell reads (shell.qml binds both): keys at a locked screen are
// a password being typed, by him or not, so a reader takes a "here" said
// locked as ending no absence; a line without it, as a shell before this
// wrote, reads as not locked. A reader takes a line said over three
// minutes ago, missing or unreadable as unheard. It holds the word, its
// times and the lock's word, and nothing of what he typed or where.
//
// The compositor counts a monitor's time from its making, so a shell a
// switch restarted an hour into a stillness would say him here for an
// hour more, and the bell would ring through the rest of a night. So a
// shell starting reads the line the one before it left: where that says
// "still", this one says so too until its first second has passed with no
// key, then asks who's marked at the machine (swayidle-away's
// someone-at-the-machine, there from a key until two minutes after the
// last). Nobody marked leaves the stillness as it began; someone marked,
// or a key, says him here from then. Where no watcher keeps that mark, a
// key between the two shells isn't seen, and his keys read still until
// his next.
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import QtQuick
import "Stillness.js" as Stillness

Singleton {
    id: root

    // The word and its times (Stillness.js).
    property var state: Stillness.unseen()
    // When the line was last written, which is also the clock the hour is
    // read by: it moves each minute, so the hour is said within one.
    property real said: 0
    readonly property bool gone: Stillness.hourGone(state, said)
    // The shell before said his keys still, and this one's first second
    // hasn't yet said whether they still are.
    property bool owed: false
    // Whether the lock is asked for or up, which shell.qml binds to
    // Lock.qml's `held`. The line says it at each change.
    property bool locked: false
    onLockedChanged: say()

    Component.onCompleted: {
        const was = Stillness.read(kept.text());
        if (was !== null) {
            state = was;
        }
        owed = was?.word === "still";
        say();
    }

    function say(): void {
        said = Date.now();
        kept.setText(Stillness.line(state, said, locked));
    }

    // A second with no key, or a key after one. The first second without
    // one asks who's marked at the machine, where a stillness is owed a
    // look; a key ends what is owed and any stillness said.
    function stilled(still: bool): void {
        if (still) {
            if (owed) {
                someone.reload();
            }
            return;
        }
        if (!owed && state.word !== "still") {
            return;
        }
        owed = false;
        state = Stillness.came(state, Date.now());
        console.info("still: a key, so Joel is at the machine again");
        say();
    }

    // Whether someone is marked at the machine, heard once that's asked.
    // Asked only while a look is owed and no key has come.
    function settle(there: bool): void {
        if (!owed || !quiet.isIdle) {
            return;
        }
        owed = false;
        if (there) {
            state = Stillness.came(state, Date.now());
        }
        console.info(there
            ? "still: the shell before said his keys still, but someone is marked at the"
            + " machine, so he's here"
            : "still: the shell before said his keys still and nobody is marked at the"
            + " machine, so they're still from when it said");
        say();
    }

    IdleMonitor {
        id: quiet
        timeout: 1
        respectInhibitors: false
        onIsIdleChanged: root.stilled(isIdle)
    }

    IdleMonitor {
        timeout: 600
        respectInhibitors: false
        onIsIdleChanged: {
            if (isIdle) {
                root.state = Stillness.went(root.state, Date.now());
                root.say();
            }
        }
    }

    // The line is said again each minute, so a reader can tell a shell
    // that stopped from one with nothing new to say: one over three
    // minutes old is unheard. No shorter wait is owed anything, and the
    // hour is read by the same clock.
    Timer {
        interval: 60000
        repeat: true
        running: true
        onTriggered: root.say()
    }

    FileView {
        id: kept
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/quickshell-still`
        printErrors: false
        // Read as the shell starts, before its own first line goes over it.
        blockLoading: true
        blockWrites: true
        // Whole by rename, so a reader never finds half a line.
        atomicWrites: true
    }

    FileView {
        id: someone
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/someone-at-the-machine`
        printErrors: false
        onLoaded: root.settle(true)
        onLoadFailed: root.settle(false)
    }
}
