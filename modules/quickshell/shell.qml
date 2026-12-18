// Joel's desktop shell: everything on screen that isn't a window. Each part
// is a file beside this one, and all of them draw from Theme.qml, which
// home.nix writes from jitsusama.theme. Quickshell's own guide to every type:
// https://quickshell.org/docs/
import qs
import Quickshell
import QtQuick

ShellRoot {
    // A network wanting a sign-in is told of as wifid says so, and its notice taken back once
    // it's done (SignIn.qml), so the sign-in is made at start: QML makes a singleton only when
    // it's first used, and only a press on Sign in would make it otherwise (2026-11-15).
    Component.onCompleted: SignIn.follow()

    Wallpaper {}
    Notifications {
        launcher: theLauncher
    }
    Polkit {}
    Askpass {}
    Volume {}
    Volume {
        input: true
    }
    Brightness {}
    // A copy a session makes to his clipboard is signed for a moment, above
    // where those meters stand. Made here, it makes the singleton that
    // answers the act's ask (CopySign.qml), which QML makes only when it's
    // first used.
    CopySignLine {}
    KeyboardMap {}
    Power {}

    OpenBelow {
        id: theGrid
    }

    Lock {
        id: theLock
    }

    Launcher {
        id: theLauncher
        lock: theLock
        grid: theGrid
    }

    Margin {
        launcher: theLauncher
    }

    // What lives beside the launcher keeps still while its card is up, from
    // the moment it begins drawing, so nothing else draws while Joel's keys
    // are in it (Launched.qml).
    Binding {
        target: Launched
        property: "up"
        value: theLauncher.cardUp
    }

    // The machine queue is drawn only in the launcher, so the node's record
    // of it is watched only while that's open (Jobs.qml).
    Binding {
        target: Jobs
        property: "showing"
        value: theLauncher.open
    }

    // Now's row tells a timer's time left only while the launcher is open
    // to show it (pieces/Timers.qml).
    Binding {
        target: HeldTimers
        property: "showing"
        value: theLauncher.open
    }

    // Sessions opened behind the lock are placed once it's let go, since
    // niri refuses every move while locked (Sessions.qml).
    Binding {
        target: Sessions
        property: "behindTheLock"
        value: theLock.held
    }

    // The want bell is held once his keys have been still an hour, and rings
    // again from his first key (Still.qml). Naming it here also starts it
    // with the shell, so its line is written from the start.
    Binding {
        target: Sessions
        property: "stillAnHour"
        value: Still.gone
    }

    // A session his press began is raised over no key or pointer of his
    // that came since the press, in whatever window (Sessions.qml's
    // rowShown): Still.qml tells of each second with none and each key
    // after one, whatever window has them.
    Binding {
        target: Sessions
        property: "keysInUse"
        value: Still.inUse
    }

    // Its line says the lock's word beside his keys', the one the bell
    // reads above, for what outside the shell weighs a key by it.
    Binding {
        target: Still
        property: "locked"
        value: theLock.held
    }

    Arrivals {
        launcher: theLauncher
    }

    // What other modules add, such as dictation's look, each its own file.
    Variants {
        model: Options.surfaces

        LazyLoader {
            required property string modelData

            active: true
            source: Qt.resolvedUrl(`surfaces/${modelData}`)
        }
    }
}
