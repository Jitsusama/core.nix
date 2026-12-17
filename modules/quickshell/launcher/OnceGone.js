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

// What a row his Return took is handed as it runs once the launcher is
// gone, his press: `noted`, the note its row showed after its name as the
// key came, as it was drawn, fitted to the row's width. Only the cursor's
// row is drawn its note, so `drawn` is that row as it's drawn (Choice.qml)
// and the note is `choice`'s only where `choice` is `under`, the row the
// cursor is on; any other showed none, as does one with no row drawn. A
// start reads it to say he chose the realm its row drew (Sessions.qml's
// chose), which a row whose realm gave way for want of room didn't.
function press(choice, under, drawn) {
    const noted = choice === under ? drawn?.noteWhole : null;
    return { noted: typeof noted === "string" ? noted : "" };
}
