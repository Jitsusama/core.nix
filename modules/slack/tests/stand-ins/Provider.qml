// The launcher's Provider, for tests/search.qml: a row is the fields it's
// made from, and each change is counted, so the case reads what Search
// Slack lists and when it said its list changed.
import QtQuick

QtObject {
    property string what: ""
    property int changes: 0
    default property list<QtObject> parts

    function thing(fields) {
        return fields;
    }

    function changed() {
        changes += 1;
    }
}
