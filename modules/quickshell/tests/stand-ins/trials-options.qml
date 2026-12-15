// What the account sets for the shell (Options.qml), for the cases of the
// launcher's kept trials (tests/trials-kept.qml): reports off, and the bar
// a key is said past named as 40 ms, between the times the cases give
// their keys, so a line written past any other bar is read as wrong.
pragma Singleton
import Quickshell
import QtQuick

Singleton {
    readonly property bool reports: false
    readonly property int feltPast: 40
}
