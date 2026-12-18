// For You at the top of the screen, the letters beside the margin's cat
// for what needs Joel now, one for each thing (Joel, 2026-12-14, of the
// letters and the puppy: "i actually like that quite a bit more than what
// i have now"; until then it was one tray among the margin's marks):
// true while For You holds anything that does, a session's want, a
// to-do, what a source gives him to do, a critical notice unread, a
// session's own notice standing under it in What Needs Me, the sessions
// to reopen, or a look or a thing to try lifted among them by its
// deadline or by blocking a session; and nothing while it holds none,
// so a calm margin has no empty tray (Joel's pick, VKCF3Z, 2026-11-09).
// A look or a thing to try that only waits lights nothing: the margin
// is always in his eye, and what stands there demands him, so it has to
// be something that needs him (Joel, 2026-12-06; until then it was lit
// while anything waited, and one landing to try lit it). Those still
// count in For You's own row and in what home's Now row says at its
// right. The bell and pi's want left the margin for it, since both are
// among what For You holds. It says how many need him now, the number
// For You's row says are to do (ForYouHolds.qml's needs). Its letters
// take no pointer: Super+O opens Now on For You. Now has no row of its
// own for it: it's For You's (launcher/Now.qml's above). The puppy leans on a letter while
// any of them is somebody waiting on his answer (ForYouHolds.qml's asks).
import qs
import QtQuick

Piece {
    // How many need him now, from one banding of all For You holds, so
    // it's never lit by a count read a moment before its bands.
    readonly property int needs: ForYouHolds.needs

    // Set together as that changes, so the margin never reads it wanting
    // and not lit, or lit and not wanting: two bindings would come true
    // in whichever order Qt notifies them. It waits for no card: a
    // session's want posts none (Sessions.qml), and a session's own
    // notice counts while its card is up, its row standing with its cell's
    // all the while (Holding.js's joined).
    function hold() {
        const any = needs > 0;
        wants = any;
        active = any;
    }
    onNeedsChanged: hold()
    Component.onCompleted: hold()
    hue: "voice"
    letters: needs
    waited: ForYouHolds.asks > 0
    noticed: ForYouHolds.noticed
    // How many, as For You's row says are to do.
    value: String(needs)
    title: Words.name("on:waiting")
    actions: [{
        glyph: Words.glyph("on:waiting"),
        name: Words.name("on:waiting"),
        verb: Words.verb("on:waiting"),
        // The launcher's place it goes into (Piece.qml's actions).
        into: "forYou",
        run: shell => shell.launcher.into("forYou")
    }]
}
