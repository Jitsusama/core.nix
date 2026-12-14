// What the margin shows that the margin's cat shares the gap with
// (modules/margin-cat), set by Margin.qml as each changes, so the cat
// draws her part and keeps clear of the rest without working out again
// what the margin shows. `letters` is how many are asked to lie beside
// her, one for each thing that's for Joel, and `waited` whether somebody
// waits on his answer to any of them, which the puppy stands for; both
// are said as soon as they're true, whether he's typing or not. They say
// what's asked for, not what's drawn: the ledge lays as many letters as
// fit, four at most, once she sits, and the puppy once its visit at play
// ends (MarginCatLedge.qml), and where she's on no screen none lies at
// all. `corner` is
// how wide the made things stand in a row at the top right of each screen,
// in their drawings' pixels, which are the cat's own, their last ink the
// mark rung inside the windows' right edge: her room ends before them.
// `ledge` is whether anything lays the letters at all, which the cat's
// surface says as it's made: on a machine without her a want is no letter
// and the launcher's foot wears its mark (Marks.stands), so nothing that
// wants Joel is counted here and drawn nowhere. `laid` is whether she's
// drawn on any screen now, and so whether the letters have anywhere to
// lie: she's gone over a fullscreen window, in the overview and while
// the screen is shared, and what needs him now stands in the corner
// then (Margin.qml's post).
pragma Singleton
import Quickshell
import QtQuick

Singleton {
    property int letters: 0
    property bool waited: false
    property int corner: 0
    property bool ledge: false
    property bool laid: false
}
