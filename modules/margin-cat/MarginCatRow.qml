// What's drawn of the ledge beside one screen's margin cat (MarginCatLedge.qml
// makes one, and says what lies there and why): the letters, no further
// out than her top goes, over them the puppy and the letter in its jaws,
// and over all of it the lying bag, each a drawing of the theme's in the
// cat's own pixels, put
// on the screen's own so it's as sharp at 1.5 as at 2. It settles nothing:
// the ledge says where each thing is, in her pixels out from her middle
// (MarginCatLetters.js), and this puts it there, drawn `aside` of that as
// niri's spring slides the strip under it. Kept apart from the ledge so
// each is a file read whole.
pragma ComponentBehavior: Bound
import qs
import QtQuick
import "MarginCat.js" as MarginCat
import "MarginCatLetters.js" as Letters
import "MarginCatMail.js" as Mail
import "../Pixels.js" as Pixels

Item {
    id: row

    // The ledge it draws, and how it lies there (the ledge's laid()).
    required property var ledge
    readonly property var lies: ledge.lies

    // Named, and each thing it draws, undermost first, so the view's case
    // can hold the order they're drawn in.
    objectName: "row"

    anchors.fill: parent

    // Where `at` logical pixels falls on one of the screen's own.
    function snapped(at: real): real {
        return Math.round(at * ledge.ratio) / ledge.ratio;
    }

    // Where a drawing is put that begins `out` of her pixels from her
    // middle, within the stretch that's drawn.
    function put(out: real): real {
        return lies ? snapped(Letters.put(lies, out) - ledge.within.from) : 0;
    }

    // Where the puppy's drawing, or the letter in its jaws, is put that
    // begins `out` of her pixels from her middle, within its own stretch.
    function reached(out: real): real {
        return lies ? snapped(Letters.put(lies, out) - ledge.reach.from) : 0;
    }

    // The letters, drawn no further than her top goes.
    Item {
        id: laid

        objectName: "pile"
        x: row.snapped(row.ledge.within.from + row.ledge.aside)
        y: row.lies ? row.snapped(row.lies.y) : 0
        width: row.snapped(row.ledge.within.to + row.ledge.aside) - x
        height: row.ledge.wide
        clip: true
        visible: row.lies !== null

        // The pile, the top letter over those under it, and only on her
        // side of the bag's lip.
        Item {
            readonly property real from: Math.min(row.lies?.middle ?? 0, row.ledge.lip)

            x: row.snapped(from - row.ledge.within.from)
            width: row.snapped(Math.abs(row.ledge.lip - (row.lies?.middle ?? 0)))
            height: parent.height
            clip: true

            Repeater {
                model: Letters.MOST

                Drawn {
                    required property int index
                    readonly property bool lain: index < row.ledge.lie.length

                    x: lain ? row.put(row.ledge.lie[index]) - parent.x : 0
                    z: Letters.MOST - index
                    rows: lain ? Theme.pixels.letter : []
                    tones: Theme.made
                }
            }
        }
    }

    // The puppy and the letter in its jaws, over the pile and under the
    // lying bag: within her top too, but for its way in and out, when it's drawn
    // from the screen's top down to her ground, and on to the screen's
    // edge past the end it bounds over, so it comes from off the screen
    // and never out of bare desktop at her window's corner (Joel,
    // 2026-12-15: "i hate how he just appears when the kitty picks a
    // spot").
    Item {
        id: his

        objectName: "puppy"

        readonly property real ground: row.lies ? row.snapped(row.lies.y) : 0
        readonly property var held: row.ledge.held

        x: row.snapped(row.ledge.reach.from + row.ledge.aside)
        width: row.snapped(row.ledge.reach.to + row.ledge.aside) - x
        // Down to her ground, and on down to the puppy's own where it
        // stands on a top under hers, her way having climbed.
        height: ground + row.ledge.wide + Math.max(0, -row.ledge.lifted) * row.ledge.pixel
        clip: true
        visible: row.lies !== null

        // The letter in the puppy's jaws, over the puppy as the script
        // says, so all its ink shows and it's the size of the laid ones
        // (Joel, 2026-12-16 16:33Z: "he holds a letter smaller than the
        // ones that are put down"; its end lay hidden behind his chest).
        Drawn {
            x: his.held ? row.reached(his.held.x) : 0
            y: his.ground + (his.held ? his.held.y * row.ledge.pixel : 0)
            z: his.held?.over ? 4 : 1
            rows: his.held ? Theme.pixels.letter : []
            tones: Theme.made
        }

        Drawn {
            x: row.reached(row.ledge.puppyAt)
            y: his.ground - row.ledge.lifted * row.ledge.pixel
            z: 2
            rows: MarginCat.turned(Theme.pixels[row.ledge.pose] ?? [],
                row.ledge.faces * row.ledge.side)
            tones: Theme.tone
        }
    }

    // The lying bag, its mouth to her, no further out than her top goes:
    // over the pile, so a letter under its lip is hidden, and over the
    // puppy and the letter in its jaws, since it came down the puppy's
    // near side and lies between it and Joel. The puppy has to stand
    // over the bag to work at its lip, and with the bag drawn under it
    // three of the bag's 20 columns showed past its rump: the bag seemed
    // to shrink to nothing and grow back (Joel, 2026-12-17: "Even his bag
    // changes sizes when it is on or off him"). Over the puppy it's seen
    // whole wherever the puppy stands, and a letter tugged out comes from
    // under its lip.
    Item {
        objectName: "bag"
        x: laid.x
        y: laid.y
        width: laid.width
        height: laid.height
        clip: true
        visible: laid.visible

        Drawn {
            x: row.put(row.ledge.bagAt)
            rows: row.ledge.bagAt < 0 ? []
                : MarginCat.turned(Theme.pixels[Mail.DRAWN.bag] ?? [], -row.ledge.side)
            tones: Theme.tone
        }
    }

    // A drawing's runs of one shade, each a rectangle in the shade its
    // letter names in `tones`, a made thing's or an animal's, each of its
    // pixels one of the cat's across.
    component Drawn: Item {
        id: drawn

        required property var rows
        required property var tones

        width: row.ledge.wide
        height: row.ledge.wide

        Repeater {
            model: Pixels.toned(drawn.rows)

            Rectangle {
                required property var modelData

                x: modelData.x * row.ledge.pixel
                y: modelData.y * row.ledge.pixel
                width: modelData.across * row.ledge.pixel
                height: row.ledge.pixel
                antialiasing: false
                color: drawn.tones[modelData.tone] ?? Theme.text
            }
        }
    }
}
