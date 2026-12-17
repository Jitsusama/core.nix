// The margin: what's true that Joel would otherwise forget, in pictures, in
// the gap the windows already leave above them, without covering one
// (docs/design.md, Shape and Kinds, the margin). No words stand there and
// no row of marks (Joel, 2026-12-14: "I am not a fan of the icons on the
// top of my screen", "i want a simple screen", "i don't like squinting to
// make thiyngs out"; and of the letters, the puppy and the corner's
// things: "i actually like that quite a bit more than what i have now").
//
// Each overview piece with a mark that's true right now is one of three
// (Marks.stands). One the theme draws as a made thing stands as that thing
// in the top right corner of each screen: a camera on its tripod while a
// program reads one, a microphone while a call hears him, a screen while
// it's shared or recorded, the moon while notices are held, a battery
// while it runs low. One that wants him and has no picture is a letter
// beside the margin's cat, which draws them (modules/margin-cat): this
// says only how many, and whether somebody waits on his answer to any
// (MarginSays.qml). The rest, what was left on, is the launcher's to say,
// in its foot and in Now, as is a want on a machine with no cat to lay
// its letter. Nothing true, nothing drawn.
//
// A thing is pixel art on the cat's grid, in shades of the text inside the
// cat's own outline (Theme.made), each of its pixels a whole one of the
// screen's, so it's as sharp at 1.5 as at 2, standing on her ground line
// at her height (Marks.laid). They read from the corner inward by how
// much each asks, what's on air first, a step inside the windows' edge.
// What's lit on one says how it stands: its lamp while it's on air, out
// while a call only rings, and out for a while once it has gone
// (jitsusama.quickshell.margin.linger),
// so a camera let go is still seen to have been on; a battery's last
// charge in the warning, and in the alert once it needs him now.
//
// What comes, comes at once, whether he's typing or not (Joel,
// 2026-12-14: "I really don't want my typing stopping anything"): a
// letter lies and a thing stands as soon as it's true, and neither
// waits for his keys to go. Nothing here hears them: what still waits
// is said where it does, a thing lingering once it's gone and one held
// back for its card. A thing that came true by itself comes up from
// behind the windows' edge, since a rise says something came, and what
// his own keys turned on stands where it is, since he's looking for it.
//
// Where no letter can lie, as over a fullscreen window, a letter for
// what needs him now stands in the corner with the things instead, and
// the calm ones wait for the cat to be on a screen again
// (Marks.settled): that's about where a letter can lie, never about his
// keys.
//
// What each is, in words, and what can be done about it, is the launcher's
// Now (launcher/Now.qml): Super+O opens it, and clicking a thing opens it
// on that thing's row. A piece whose program has a card on screen saying
// the same, as a call ringing, waits for the card to go: a card or a
// picture, never both. The overview draws nothing of its own, so the
// corner stays while it's open.
pragma ComponentBehavior: Bound
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import QtQuick
import "Marks.js" as Marks
import "Pixels.js" as Pixels

Scope {
    id: root

    // The launcher, which says what the things are.
    required property var launcher

    // Every piece with a mark that's true now, as { entry, piece, mark,
    // drawn, kind, hushed, order, tone }: `mark` its name, `drawn` the mark it's
    // drawn as, which a piece may change (Piece.qml's markGlyph).
    readonly property var lit: Facts.all
        .filter(fact => fact.entry.mark !== null && fact.piece
            && fact.piece.present && fact.piece.active && !fact.piece.collected)
        .map(fact => ({
            entry: fact.entry,
            piece: fact.piece,
            mark: fact.entry.mark,
            drawn: fact.piece.markGlyph || fact.entry.mark,
            app: fact.piece.app,
            kind: fact.piece.kind,
            hushed: fact.piece.hushed,
            order: fact.place,
            tone: Marks.tone(fact.piece)
        }))
    // What was on air and has just gone, which stays a while, its lamp
    // out (Marks.lingers), and what was lit before the last change.
    property var kept: []
    property var before: []
    readonly property int linger: Options.margin.linger * 1000
    // What has just come true and waits a moment for its card
    // (Marks.awaited), long enough for a notice to be sent and shown on a
    // busy machine; with no card coming, the picture is that much late,
    // which nobody waits on. Nothing waits where the machine draws no
    // card (`notices.reach`), since none is coming.
    property var waits: []
    readonly property int wait: 2000
    readonly property var waiting: waits.map(one => one.mark)
    // The programs with a card on screen, whose pieces wait for it to go,
    // as a card or a picture, never both; none while the launcher has
    // gathered them. One resting off the screen has no card up, and where
    // the machine draws no card none ever is: a held notice is open a
    // moment before it's said to rest, and its piece would drop and come
    // again for that moment.
    readonly property var carded: Notices.gathered || !Options.notices.cards ? []
        : Object.keys(Notices.live).filter(id => !(id in Notices.resting))
            .map(id => Notices.live[id].appName.toLowerCase())
    // What's true and has no card up, with what lingers, left to right
    // as the corner reads, each with how it stands at the top of the
    // screen (`as`): a thing, with its drawing's rows, a letter, or
    // neither, which the launcher alone says.
    readonly property var held: Marks.arranged(lit
        .filter(thing => !root.waiting.includes(thing.mark))
        .filter(thing => thing.piece.app === ""
            || !root.carded.includes(thing.piece.app.toLowerCase()))
        .concat(kept.map(one => one.thing)))
        .map(thing => Marks.heldAs(thing, Theme.pixels[thing.drawn] ?? null, MarginSays.ledge))

    // The corner's things as drawn, each picture once, and the letters
    // said to the cat, each as soon as it's true (Marks.settled); set as
    // what's held changes rather than bound to it, since the things read
    // what they last were, so one that already stood doesn't rise again.
    property var things: []
    // The marks of those drawn before the last change, so only one that
    // has just come rises.
    property var stood: []
    property int letters: 0
    property bool waited: false
    // SCRATCH, never merged: a run that pictures the puppy says somebody
    // waits on the letters, which only a session's ask says otherwise.
    property bool pictured: false
    property int forced: -1
    IpcHandler {
        target: "pictured"

        function waits(on: string): void {
            root.pictured = on === "yes";
            root.settled();
        }

        // SCRATCH: how many letters the margin says, whatever is held; "held" for what is.
        function letters(count: string): void {
            root.forced = count === "held" ? -1 : Number(count);
            root.settled();
        }
    }
    // Whether letters are laid on this machine and can lie nowhere now:
    // the cat is drawn on no screen, as over a fullscreen window, in the
    // overview or while the screen is shared (MarginSays.laid). Said only
    // once she has been gone a while (`gone`), since she's nowhere for a
    // moment as he changes workspace, and a letter that stood in the
    // corner for that moment would blink.
    property bool nowhere: false
    // How long she's gone from every screen before letters are said to
    // lie nowhere, in milliseconds: two seconds, well past the moment a
    // change of workspace has her nowhere, and soon enough that what
    // needs him now over a fullscreen window is in the corner while it
    // still does. It waits on her, not on his keys. No case holds the
    // wait itself: the desktop's test of a fullscreen window waits for
    // the letter to stand, which it would with none.
    readonly property int gone: 2000
    readonly property bool unlaid: MarginSays.ledge && !MarginSays.laid
    onUnlaidChanged: {
        if (unlaid) {
            unlaying.restart();
        } else {
            unlaying.stop();
            nowhere = false;
        }
    }
    Timer {
        id: unlaying
        interval: root.gone
        onTriggered: root.nowhere = true
    }
    // What stands in the corner for the letters of what needs him now,
    // where none can lie (Marks.settled): the letter itself, once, however
    // many press, shaped as the things held are so it's laid and told as
    // one.
    readonly property var post: nowhere ? {
        entry: { mark: "post" },
        piece: { value: "" },
        mark: "post",
        drawn: "letter",
        app: "",
        kind: "wants",
        hushed: false,
        order: 0,
        tone: "strong",
        rows: Theme.pixels.letter,
        as: "thing",
        arrives: true
    } : null
    onPostChanged: settled()

    // Read from what's held itself: a property bound to it would still say
    // what it last was as this runs, on the same change, and a camera let
    // go would stand forever.
    function settled() {
        const next = Marks.settled({
            things: root.things,
            stood: root.stood
        }, root.held, root.post);
        if (next.things !== root.things) {
            root.stood = next.stood;
            root.things = next.things;
        }
        root.letters = root.forced >= 0 ? root.forced : next.letters;
        root.waited = root.letters > 0 && (next.waited || root.pictured);
        root.settledOf = root.held;
    }
    // What was held as it last settled, for what must know the things
    // drawn are of what's held now and not of a turn before.
    property var settledOf: []

    // Once what's held has caught up, not at each step of it: For You's
    // count and the notices it counts reach here as two changes, one after
    // the other, and settled between them the count of one turn would be
    // weighed against the notices of the turn before.
    onHeldChanged: Qt.callLater(root.settled)

    // Lingers what just went, holds back what just came for its card, and
    // wakes when the soonest of either is due.
    function settle() {
        const at = Date.now();
        root.kept = Marks.lingers(root.kept, root.before, root.lit, {
            at,
            linger: root.linger
        });
        const moment = { at, wait: root.wait };
        root.waits = !Options.notices.cards ? []
            : Marks.awaited(root.waits, root.before, root.lit, moment);
        root.before = root.lit;
        const times = root.kept.concat(root.waits).map(one => one.until);
        if (times.length === 0) {
            due.stop();
            return;
        }
        const soonest = times.reduce((soon, until) => Math.min(soon, until), times[0]);
        due.interval = Math.max(0, soonest - at);
        due.restart();
    }

    onLitChanged: settle()

    // What the cat shares the gap with (MarginSays.qml): the letters she
    // draws beside her, and how wide the corner's row stands, in its
    // drawings' pixels, which are her own.
    Binding {
        target: MarginSays
        property: "letters"
        value: root.letters
    }
    Binding {
        target: MarginSays
        property: "waited"
        value: root.waited
    }
    Binding {
        target: MarginSays
        property: "corner"
        value: Marks.across(root.things)
    }

    Timer {
        id: due
        onTriggered: root.settle()
    }

    // Opens Now with this thing's row selected, drawn from what the closed
    // launcher kept as its chord's is and landing on the row as it comes
    // (intoOn): opened whole, Joel's clicks took 51 and 89 ms to the
    // screen, 19 and 34 of it making Now again (2026-11-17, 10:07 and
    // 10:21).
    function show(thing) {
        // The corner's letter is For You's row or a piece's, whichever
        // presses, so it opens Now where it opens by itself.
        const key = `on:${thing.entry.mark}`;
        root.launcher.intoOn("on", row => row.key === key);
    }

    Variants {
        model: Quickshell.screens.filter(screen => screen.name !== "")

        PanelWindow {
            id: window

            Counted { name: `margin ${window.modelData?.name ?? ""}` }

            required property ShellScreen modelData

            // The window's own ratio, which a fractional scale sets, rather
            // than the screen's, as Hairline.qml reads it: the screen says
            // a whole one.
            readonly property real ratio: row.Window.window?.devicePixelRatio
                ?? (row.Screen.devicePixelRatio > 0 ? row.Screen.devicePixelRatio : 1)
            // Where each thing stands on this screen (Marks.laid).
            readonly property var laid: Marks.laid(root.things, {
                across: window.width,
                gap: Theme.gap,
                inside: Theme.space.rung.mark,
                ratio: window.ratio
            })

            screen: modelData
            visible: root.things.length > 0
            // The screen's whole width and the gap's depth, so the things
            // move along it and the surface never resizes under them; it's
            // clear, and only the things take the pointer. What comes
            // rises from under its foot, which is the windows' edge.
            anchors.top: true
            anchors.left: true
            anchors.right: true
            implicitHeight: Theme.gap
            exclusionMode: ExclusionMode.Ignore
            color: "transparent"
            WlrLayershell.layer: WlrLayer.Overlay
            WlrLayershell.namespace: "margin"
            WlrLayershell.keyboardFocus: WlrKeyboardFocus.None

            // Only the things take the pointer, so the gap beside them is
            // still the windows'.
            mask: Region {
                x: Math.floor(window.width - window.laid.reaches)
                width: Math.ceil(window.laid.reaches)
                height: window.height
            }

            // A thing coming or going changes what's drawn while the margin
            // stays up.
            Reported {
                id: reported
                name: "margin"
            }

            Connections {
                target: root

                function onThingsChanged() {
                    reported.changed();
                    window.later();
                }

                function onHeldChanged() {
                    window.later();
                }

                function onLettersChanged() {
                    window.later();
                }

                function onWaitedChanged() {
                    window.later();
                }
            }

            // What each thing stands for, which its report says, so a test
            // reads it as it is now: For You's count changes with its letters
            // lying. Followed only while the shell reports, so nothing else
            // pays for it.
            readonly property string states: Options.reports
                ? root.held.map(thing => thing.piece.value).join("\n") : ""
            onStatesChanged: later()
            // Said again as the things are laid out anew, since the report
            // says where each stands: this window has no width until its
            // first frame, and one said then stood nowhere.
            onLaidChanged: later()

            // A recording waits for its screen to be drawn, so its first
            // frame holds it (Recorder.qml). A frame begun before it came
            // may still be shown after, without it, so only a frame begun
            // since tells it; and what's held settles a turn after it
            // changes, so it's asked of what last settled, or a frame of
            // the things from before would let the recording go.
            readonly property bool marking: Recorder.held !== null
                && root.settledOf.some(thing => thing.mark === "recording" && thing.as === "thing")
                && root.things.length > 0
            property bool markBegun: false

            // A recording begun while the screen already stands for a share
            // changes nothing drawn, so no frame would come by itself and
            // the recording would wait out its own second: one is asked for.
            onMarkingChanged: {
                markBegun = false;
                if (marking)
                    row.Window.window?.update();
            }

            Connections {
                target: row.Window.window
                enabled: window.marking

                function onAfterAnimating() {
                    window.markBegun = true;
                }

                function onFrameSwapped() {
                    if (window.markBegun)
                        Recorder.marked();
                }
            }

            // Says what's shown once the pieces' words have caught up.
            function later() {
                if (Options.reports)
                    Qt.callLater(window.tell);
            }

            // What the top of the screen shows, the corner's things and
            // then what lies as letters once they lie; then everything
            // the margin holds and how each stands, so a test sees what
            // Joel sees and what he's spared: the role each wears, what it
            // stands as (nothing for what only the launcher says), and
            // for a thing that's drawn where on this screen its drawing's
            // square begins and how big each of its pixels is, in logical
            // pixels.
            function tell() {
                const placed = window.laid.placed;
                const lying = root.letters > 0
                    ? root.held.filter(thing => thing.as === "letter") : [];
                const shown = root.things.concat(lying).map(thing => thing.entry.mark);
                const drawn = root.things.map(thing => thing.mark);
                const rest = root.held.filter(thing => !drawn.includes(thing.mark));
                Report.say(`holds margin ${shown.join(" ")}`);
                Report.say(`sets margin ${JSON.stringify(root.things.concat(rest).map((thing, nth) => ({
                    mark: thing.entry.mark,
                    drawn: thing.drawn,
                    kind: thing.kind,
                    tone: thing.tone,
                    as: thing.as,
                    at: nth < placed.length ? [placed[nth].x, placed[nth].y] : null,
                    pixel: nth < placed.length ? window.laid.pixel : null,
                    state: thing.piece.value
                })))}`);
                Report.say(`says margin ${JSON.stringify({
                    letters: root.letters,
                    waited: root.waited
                })}`);
            }

            Item {
                id: row

                anchors.fill: parent

                // One for each thing, made again only as the things
                // change, never for the screen's width or scale being
                // worked out anew, which would have one that already
                // stood rise a second time.
                Repeater {
                    model: root.things

                    Item {
                        id: slot

                        required property var modelData
                        required property int index
                        readonly property var thing: modelData
                        // Where it stands, once this screen has laid out
                        // the things as they are now.
                        readonly property var place: window.laid.placed[index] ?? { x: 0, y: 0 }
                        readonly property var worn: Marks.relit(thing.tone, thing.kind)
                        readonly property real pixel: window.laid.pixel
                        // Up from behind the windows' edge as it comes,
                        // where it has just come true by itself, and
                        // where it stands otherwise (Marks.risen).
                        property real risen: Marks.risen(root.stood, thing)

                        x: place.x
                        y: place.y + (1 - risen) * (window.height - place.y)
                        width: thing.rows.length * pixel
                        height: width

                        Component.onCompleted: risen = 1

                        Behavior on risen {
                            NumberAnimation {
                                duration: Theme.motion.medium
                                easing.type: Easing.BezierSpline
                                easing.bezierCurve: Theme.motion.curve
                            }
                        }

                        Repeater {
                            model: Pixels.toned(slot.thing.rows)

                            Rectangle {
                                required property var modelData

                                x: modelData.x * slot.pixel
                                y: modelData.y * slot.pixel
                                width: modelData.across * slot.pixel
                                height: slot.pixel
                                antialiasing: false
                                color: Theme.made[slot.worn[modelData.tone] ?? modelData.tone]
                                    ?? Theme.text
                            }
                        }

                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.show(slot.thing)
                        }
                    }
                }
            }
        }
    }
}
