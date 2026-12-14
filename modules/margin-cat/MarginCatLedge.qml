// What lies on the ledge beside one screen's margin cat (MarginCatScreen.qml
// makes one): a letter for each thing that's for Joel, in a row on her
// ground line, and the puppy on duty, sitting beside the letter nearest
// her while somebody waits on his answer to one (Joel, 2026-12-14, of the
// letters, the puppy and the corner's things: "i actually like that quite
// a bit more than what i have now"). The margin says how many and whether
// one is waited on (MarginSays.qml), each as soon as it's true, whether
// he's typing or not, and this waits on her seat, and its puppy on the
// visit at play ending, never on his typing (Joel, 2026-12-14: "I
// really don't want my typing stopping anything"): neither this nor its
// script names what hears his keys, which the margin's check reads them
// for (the-margins-things-stand-level). What her screen hands this, her
// seat, what she's doing and the visit, that check doesn't read, since
// MarginCatScreen.qml hears his keys for her play. MarginCatLetters.js
// works out where each lies and how it comes and goes; this draws it: in
// the cat's own pixels, the
// letters in a made thing's shades and the puppy in an animal's, each up
// from behind the windows' edge and back down behind it, a frame each
// time the screen draws while one moves and none at rest. They lie where
// she sits, on her window or on the floor of an empty workspace, up there
// from below the screen's own edge, so where she's gone, in fullscreen,
// the overview or a shared screen, they're gone with her, on the surface
// that draws her.
pragma ComponentBehavior: Bound
import qs
import QtQuick
import "MarginCat.js" as MarginCat
import "MarginCatLetters.js" as Letters
import "../Pixels.js" as Pixels

Item {
    id: ledge

    // Each of her drawing's pixels and the screen's to a logical one, her
    // size, the air under her feet and the screen's width, as her screen
    // has them.
    required property real pixel
    required property real ratio
    required property real wide
    required property real air
    required property real across
    // Her seat on the window she sits on, or on the floor, and that
    // window's tile, or null; and what she does now, as Letters.holds
    // takes it.
    required property var home
    required property var column
    required property var doing
    // Whether the launcher's card is up, under which nothing moves, and
    // whether the puppy is at play with her, since there is one puppy.
    required property bool carded
    required property bool visited

    // What the margin says: how many letters, and whether the puppy stands
    // for one, which waits for its visit at play to end.
    readonly property int asked: MarginSays.letters
    readonly property bool duty: MarginSays.waited && !visited
    // The corner the made things stand in, which her room ends before.
    readonly property var corner: Letters.corner({
        across,
        gap: Theme.gap,
        inside: Theme.space.rung.mark,
        wide: MarginSays.corner,
        pixel
    })

    // Where the row is laid, her seat as it was laid there, or null, and
    // where it's drawn, which is there until what was up has gone down,
    // so it goes down where it lay; and how it stands (Letters.bare), each
    // part set only as it changes, so a letter rising lays nothing out
    // again.
    property var laidAt: null
    property var drawnAt: null
    property var ups: [0, 0, 0, 0]
    property bool past: false
    property string pose: ""
    property real puppyUp: 0
    property bool met: false
    property int side: 0
    property string beat: ""
    // The showing under way (Letters.shows), or null at rest, and what it
    // was planned for, so the same want plans nothing again.
    property var showing: null
    property string wantedFor: ""

    // The row as it lies on the side it's up on, and as it would on
    // either, which it takes only as it comes up from nothing.
    readonly property var lies: laid(side)
    readonly property var free: laid(0)
    // What she keeps off as she plays and wanders, the corner and the row.
    readonly property var keeps: Letters.kept(home, across, corner, lies?.spans ?? null)

    // Said as a letter comes to lie or goes, or the puppy changes its
    // pose, so her report says what's drawn (says()).
    signal changed()

    function laid(held: int): var {
        return Letters.laid({
            seat: drawnAt,
            wide,
            tall: wide,
            pixel,
            air,
            column,
            across,
            corner,
            count: asked,
            duty,
            past,
            side: held
        });
    }

    function stands(): var {
        return {
            up: ups,
            past,
            puppy: pose === "" ? null : { pose, up: puppyUp },
            met,
            side
        };
    }

    // What her report says of the ledge (Letters.said).
    function says(): var {
        return Letters.said(Object.assign(stands(), { beat }), lies, asked);
    }

    // How it now stands, `now` (Letters.frame), each part set as it changes.
    function stood(now: var): void {
        const whole = up => up.filter(one => one >= 1).length;
        const tells = whole(now.up) !== whole(ups) || (now.puppy?.pose ?? "") !== pose
            || (now.beat ?? "") !== beat;
        if (now.up.some((one, place) => one !== ups[place]))
            ups = now.up;
        past = now.past;
        pose = now.puppy?.pose ?? "";
        puppyUp = now.puppy?.up ?? 0;
        met = now.met;
        side = now.side;
        beat = now.beat ?? "";
        if (tells)
            changed();
    }

    // Lays the row where she sits and sets it on its way to what's wanted,
    // from how it stands (Letters.lays, Letters.shows); at once under the
    // launcher's card.
    function settle(): void {
        const lay = Letters.lays({
            laid: laidAt,
            drawn: drawnAt,
            up: pose !== "" || ups.some(one => one > 0)
        }, Object.assign({ home }, doing));
        if (JSON.stringify(lay.laid) !== JSON.stringify(laidAt))
            laidAt = lay.laid;
        if (JSON.stringify(lay.drawn) !== JSON.stringify(drawnAt))
            drawnAt = lay.drawn;
        const wanted = Letters.wants(stands(), lay.here, duty, { held: lies, free });
        const wants = JSON.stringify(wanted);
        if (wants === wantedFor)
            return;
        wantedFor = wants;
        const next = Letters.shows(stands(), wanted, {
            rises: Theme.motion.medium,
            sinks: Theme.motion.short,
            slowdown: Theme.motion.slowdown
        });
        if (next.stages.length === 0 || carded) {
            clock.stop();
            showing = null;
            stood(next.done);
            later();
            return;
        }
        showing = next;
        clock.restart();
    }

    // Each change read once the turn that made it is done, so a letter
    // and the word that somebody waits on it, said together, are one want.
    function later(): void {
        Qt.callLater(ledge.settle);
    }

    // Her report says how many the margin asks for, so it's said again as
    // that changes though nothing drawn does: a row already down, for her
    // being off her seat, has nothing to take down for the last one read.
    onAskedChanged: {
        later();
        changed();
    }
    onDutyChanged: later()
    onHomeChanged: later()
    onDoingChanged: later()
    onLiesChanged: later()
    onCardedChanged: {
        if (!carded || showing === null)
            return;
        clock.stop();
        stood(showing.done);
        showing = null;
        later();
    }
    Component.onCompleted: later()

    FrameAnimation {
        id: clock

        onTriggered: {
            const now = Letters.frame(ledge.showing, clock.elapsedTime * 1000);
            ledge.stood(now);
            if (now.done) {
                clock.stop();
                ledge.showing = null;
                // Gone down where it lay, it may be laid where she sits now.
                ledge.later();
            }
        }
    }

    // Where `at` logical pixels falls on one of the screen's own.
    function snapped(at: real): real {
        return Math.round(at * ratio) / ratio;
    }

    // Drawn only above the windows' edge, or the screen's on its floor,
    // so each comes up from behind it and goes back down behind it, never
    // appearing in open space.
    Item {
        width: ledge.width
        height: ledge.lies ? ledge.snapped(ledge.lies.edge) : 0
        clip: true
        visible: ledge.lies !== null

        Repeater {
            model: Letters.MOST

            Item {
                id: letter

                required property int index
                readonly property real up: ledge.ups[index]
                readonly property bool lain: up > 0 && index < (ledge.lies?.places.length ?? 0)

                visible: lain
                x: lain ? ledge.snapped(ledge.lies.places[index]) : 0
                y: lain ? ledge.snapped(ledge.lies.y + (1 - up) * ledge.lies.sinks.letter) : 0
                width: ledge.wide
                height: ledge.wide

                Toned {
                    rows: letter.lain ? Theme.pixels.letter : []
                    tones: Theme.made
                    pixel: ledge.pixel
                }
            }
        }

        // A step back from its letter in every pose, the letter whole
        // beside it (Letters.laid).
        Item {
            id: puppy

            readonly property bool here: ledge.pose !== "" && ledge.lies?.puppy != null

            visible: here
            x: here ? ledge.snapped(ledge.lies.puppy.x) : 0
            y: here ? ledge.snapped(ledge.lies.y
                + (1 - ledge.puppyUp) * ledge.lies.sinks.puppy) : 0
            width: ledge.wide
            height: ledge.wide

            Toned {
                rows: puppy.here ? MarginCat.turned(Theme.pixels[ledge.pose] ?? [],
                    ledge.lies.puppy.facing) : []
                tones: Theme.tone
                pixel: ledge.pixel
            }
        }
    }

    // A drawing's runs of one shade, each a rectangle in the shade its
    // letter names in `tones`, a made thing's or an animal's, each of its
    // pixels `pixel` across.
    component Toned: Repeater {
        id: toned

        required property var rows
        required property var tones
        required property real pixel

        model: Pixels.toned(rows)

        Rectangle {
            required property var modelData

            x: modelData.x * toned.pixel
            y: modelData.y * toned.pixel
            width: modelData.across * toned.pixel
            height: toned.pixel
            antialiasing: false
            color: toned.tones[modelData.tone] ?? Theme.text
        }
    }
}
