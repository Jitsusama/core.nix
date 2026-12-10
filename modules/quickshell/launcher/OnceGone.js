// What a row asked to run once the launcher is gone waits on, worked out
// apart from Launcher.qml's runOnceGone so tests/pacing.qml holds it in
// Qt's own engine. A row asked with the launcher up waits for the frame
// that draws it closed and a moment after, as a screenshot must; one asked
// with it shut already waits that moment alone. A row asked from outside
// with the launcher shut, while his own still waited for its closed frame,
// began the moment at once, and the moment's end ran every row waiting,
// his among them, the launcher still drawn in what it captured; and each
// such ask began the moment anew, so asks that kept coming held every row
// back for as long as they came (a council, 2026-12-10).
.pragma library

// `shown` is whether the launcher was up as the row was asked, `framing`
// whether a closed frame is waited for already, and `counting` whether the
// moment after one is being counted. "frame" waits for a closed frame
// afresh, every row waiting with it, so a moment counted for an earlier
// row stops till that frame; "moment" begins the moment; and "" joins what
// is waited for already, which no row that only joins begins again.
function waitsOn(shown, framing, counting) {
    if (shown) {
        return "frame";
    }
    return framing || counting ? "" : "moment";
}

// Whether the rows held from running (the launcher's holdGone) are still
// due to run the moment they are let go, once a row has joined them
// waiting on `waits`. Only one that joins leaves them due: a wait begun
// for it is theirs too, every row running together, and left due, a
// let-go ran a row asked with the launcher up before the frame that
// draws it closed (a council, 2026-12-10).
function dueStill(waits, due) {
    return due && waits === "";
}
