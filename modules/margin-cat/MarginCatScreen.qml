// One screen's margin cat (MarginCat.qml makes one for each): where on this
// screen it sits, over the column Joel's keys are in, how it walks, hops
// and wanders there and gets about the windows between workspaces, by the
// ways MarginCatPaths.js finds, and how it's drawn, a frame each time the
// screen draws while it moves and none at rest. What it plays, and when, is the
// scene's (MarginCat.qml), which every screen's cat shares, so a stroll is
// taken by one screen alone.
// Long because its place, walks, moves and frames all hang on one surface's
// state as niri says the layout; its ways and their logic are already the
// .js files beside it, tested in Qt's engine.
pragma ComponentBehavior: Bound
import qs
import Quickshell
import Quickshell.Wayland
import QtQuick
import KeyTimes
import Heap
import "MarginCatProbe.js" as Probe
import "MarginCat.js" as MarginCat
import "MarginCatCarried.js" as Carried
import "MarginCatChases.js" as Chases
import "MarginCatFloats.js" as Floats
import "MarginCatGames.js" as Games
import "MarginCatLetters.js" as Letters
import "MarginCatPaths.js" as Paths
import "MarginCatPlays.js" as Plays
import "MarginCatPuppy.js" as Puppy
import "MarginCatShown.js" as Shown
import "MarginCatStacked.js" as Stacked
import "MarginCatTiles.js" as Tiles
import "MarginCatYarn.js" as Yarn
import "../Pixels.js" as Pixels

PanelWindow {
    id: window

    required property ShellScreen modelData
    // The screen while Quickshell still lists it, and null once it's gone.
    // Qt drops a screen from the list before it frees it, and this surface
    // outlives both a moment, while modelData stays a screen whose every
    // read warns of a dangling object: a niri event then woke the column,
    // the seat and the workspace, which read its name and width
    // (vm-screens-keep-the-launcher, 12 to 27 warnings a run on
    // 2026-11-17). Whatever an event can wake reads this instead, and
    // modelData is read only as the surface's screen and within a walk,
    // whose clocks stop as the screen goes.
    readonly property ShellScreen present: Quickshell.screens.includes(modelData)
        ? modelData : null
    onPresentChanged: {
        if (present !== null)
            return;
        walker.stop();
        mover.stop();
        resting.stop();
        leaving.stop();
    }
    // The screen's name, taken once as the surface is made, since a
    // screen keeps its name: what it says and asks of niri reads this,
    // so neither reads the screen once it's gone.
    readonly property string named: modelData?.name ?? ""
    // The scene every screen's cat shares: how lively it is, the pose it
    // holds, and the stroll or hop under way (MarginCat.qml).
    required property var scene

    // The window the keys are in, where it's on this screen's shown
    // workspace, and the cat's to sit over.
    readonly property var wanted: {
        void window.scene.settled;
        void Niri.revision;
        if (window.scene.shared || Niri.overview || Niri.current === null)
            return null;
        return tile(Niri.current) === null ? null : Niri.current;
    }
    // The window whose column the cat sits over, or last sat over
    // while it walks or waits to: the one the keys rested in for two
    // seconds, so tapping h and l along the columns never sets it
    // walking.
    property var sat: null
    // The column of the window the keys are in, as niri says its tile
    // will come to rest, so it moves with the column as niri lays
    // them out again. The shell hears that tile alone, so where the
    // cat walks from is where it's drawn, never the column it left.
    readonly property var column: {
        void window.scene.settled;
        void Niri.revision;
        return window.scene.shared || Niri.overview ? null : tile(wanted);
    }
    // Each cell in whole device pixels, and the cat's size from them.
    // The window's own ratio, which a fractional scale sets, rather
    // than the screen's, as Hairline.qml reads it. Taken a moment
    // late: showing or hiding the window sets its ratio, so read at
    // once it would change the place that showed it, a loop Joel's
    // shell said 327 times at 1.5 on 2026-11-12 from 15:12 to 15:57,
    // three around each launcher opening.
    property real ratio: cat.Screen.devicePixelRatio > 0
        ? cat.Screen.devicePixelRatio : 1
    Binding on ratio {
        value: cat.Window.window?.devicePixelRatio
            ?? (cat.Screen.devicePixelRatio > 0 ? cat.Screen.devicePixelRatio : 1)
        delayed: true
    }
    readonly property real cell: MarginCat.cell(Theme.gap, ratio) / ratio
    // Each of its drawing's pixels, MarginCat.FINE of them along a cell, which its place steps
    // by as it goes (a way's `grain`): twice the steps a second that whole cells are, so its
    // walk is drawn in as many new places as a screen at 120 Hz has frames (Joel, 2026-12-15:
    // "i want to make sure we have a good amount of frames").
    readonly property real pixel: cell / MarginCat.FINE
    readonly property real size: Math.max(1, window.scene.drawing.length) * pixel
    // The air under its feet: a cell, or what the gap leaves it (MarginCat.air).
    readonly property real air: MarginCat.air(Theme.gap, size, cell)
    // Where it'd sit over the keys' column, or along the margin from
    // it while a wander has it there, and where it's drawn: there, a
    // step of its walk, or still where it sat while it waits for the
    // keys to rest.
    // It reads nothing follow() writes, since a write there would
    // work it out again inside its own change, a binding loop.
    readonly property var there: column === null ? null
        : strolled ?? seat(column)
    // Whether the workspace this screen shows has no windows, where it
    // has no seat but the screen's floor: it falls there and sits, and
    // climbs back by an edge as windows come (VKCF3Z, 2026-11-14,
    // e5a3ee44). Never in the overview or a shared screen, where it
    // goes as ever.
    readonly property bool emptied: {
        void Niri.revision;
        return space !== null && !window.scene.shared && !Niri.overview
            && Tiles.empty(Niri.windows, space.id);
    }
    onEmptiedChanged: {
        if (emptied)
            follow();
    }
    // A stroll's: the seat it wanders to or sits at, or null for
    // its column; whether the walk under way is a scene's, which
    // hands the scene its next beat as it sits; and whether the next
    // move of its seat walks rather than carries it there, hurried
    // (true, a key bringing it back) or not (false), or null for a
    // column moving, which carries it.
    property var strolled: null
    property bool handsBack: false
    property var roams: null
    // A trip next door's (Joel, 2026-12-14: "she needs to jump over window
    // bridges"): whether it wants every tile for it, from its asking where
    // the tops beside its own are until it's home again, since the top it
    // crosses to is another window's to move or close; and the wander
    // waiting on those tiles, or null.
    property bool ranging: false
    property var ranged: null
    property var place: null
    // The column it last sat over or set off for, so its window grown,
    // shrunk or moved up or down under it walks it rather than carries
    // it (follow), the windows as follow() last saw them, and as they
    // last held the window it stands on (Tiles.before).
    property var under: null
    property var seen: []
    property var seenOn: []
    // The window it sat on that closed, when, and the windows as they
    // held it, while nothing has moved yet: niri first puts the row
    // below in the closed one's place, its windows not resized yet, and
    // only then lays the column out again, so the fall waits for that
    // (the GPU rig, 2026-11-15: it rode the row below down instead,
    // sitting, a jump of 105 px).
    property var closedOn: null
    property real closedAt: 0
    property var closedSaw: null
    // The walk under way, the window it walks to, and the step it's
    // on: its pose, by the theme's name, and the way it faces.
    property var going: null
    property var goingTo: null
    // The window it waits on the keys to rest in.
    property var waitingOn: null
    property var stepped: null
    // The walk or move that step was taken of (Shown.borne).
    property var steppedOf: null
    // Its pose and the way it faces, set only as they change, so
    // its drawing changes a few times a stride rather than on every
    // frame, which dropped five of a walk's frames on a builder; and
    // a drawing it has shown is shown again from the cells first laid
    // for it (Changing), never laid again at each change.
    property string pose: ""
    // What that pose is drawn as: itself, or, for a stride of its walk,
    // the drawing a step on from it or its stand (Ways.frame's drawing).
    property string drawing: ""
    property int facing: 0
    // Whether it's sitting still, neither going, moving, riding its
    // window's scroll, at play nor stretching, so a pointer may pet it and
    // a play may set off from where it's drawn; and since when, so one it
    // came to under isn't one that moved onto it (MarginCat.strokes).
    readonly property bool still: going === null && moving === null && !holding
        && carry === null
        && (yarnAt === null || yarnLies) && puppyAt === null && window.scene.posed === ""
        && !window.scene.stretching
    property real stillSince: -1
    // A check waits for its rest to begin before it pets it, since when
    // that comes is niri's to say.
    onStillSinceChanged: say()
    onStillChanged: {
        if (still) {
            rests();
        } else {
            satAt = -1;
            stillSince = -1;
            unpetted();
        }
    }
    // Its rest begins once niri has answered for the first frame synced
    // after it sat, which holds its cells where it sits, and counts from
    // when the shell heard that answer, on the monotonic clock. niri sends
    // the pointer over its cells as it takes the commit moving them,
    // before it answers for that frame, so however long niri was held up,
    // a pointer it came to under is felt before its rest begins, or as
    // soon after as the shell hands that enter on: 46.7 ms once in 12 on an
    // idle builder, and never under load (2026-11-24), where SETTLED gives
    // it 200. Counted from its walk's end, a builder under load held that
    // commit up to 233 ms after it sat and the cat leant on a pointer it
    // had walked under. An ask only marks the frame Qt draws for its
    // sitting pose, drawing none of its own, but for when no frame was
    // coming: a glance still draws two. Which frame took the ask, the
    // frame alone can say (MarginCat.restFrom).
    property real satAt: -1
    property int satFrom: 0
    function rests(): void {
        stillSince = -1;
        if (!window.FramePresentation.available) {
            stillSince = KeyTimes.now();
            return;
        }
        satAt = KeyTimes.now();
        // Counted before it asks, so a frame begun before the count
        // can't have taken this ask.
        satFrom = window.FramePresentation.framesBegun;
        window.FramePresentation.ask();
    }
    // A frame niri showed or let go, `frame`, as MarginCat.restFrom says.
    function restSeen(frame: int): void {
        if (satAt < 0)
            return;
        const seen = MarginCat.restFrom(frame, window.FramePresentation.timesOf(frame), satFrom,
            satAt);
        if (seen === "begins") {
            satAt = -1;
            stillSince = KeyTimes.now();
        } else if (seen === "asks") {
            window.FramePresentation.ask();
        }
    }
    // Where the pointer was last seen over it, in the screen's pixels,
    // null with none; the way it leans into it, 0 while it doesn't
    // (MarginCat.leansTo); and the way it'd lean as the pet comes.
    property var pointer: null
    property int leaning: 0
    property int leaningTo: 0
    onLeaningChanged: say()
    // Where across its cells the pointer was last seen, so a swat after
    // one crossing it reaches toward the side it left by; the way its paw
    // is out, 0 while it isn't (MarginCat.swatting); and when it last was.
    property real across: 0
    property int swatting: 0
    property real swattedAt: 0
    onSwattingChanged: say()
    // When niri showed each frame of the walk under way, how long the
    // shell took to draw each, and how many niri never showed, said
    // once it sits (Shown.walked). Kept as plain arrays, pushed
    // to, so a frame's answer notifies nothing.
    property var shown: []
    property var costs: []
    property int unseen: 0
    // How many frames had begun as it set off, so it can say how
    // many it drew, and how many steps it has taken since, so it can
    // say whether it moved on each.
    property int begunAt: 0
    property int steps: 0
    // A walk, move or play done but not yet told, its kind, while niri
    // still answers for the frames on their way as it sat: the last of
    // them, how many it began and how many steps it took, and the beats
    // of the way it was on that its clock went through (Shown.entered).
    property string telling: ""
    property int tellsAt: 0
    property int tellsBegun: 0
    property int tellsStepped: 0
    property var tellsPassed: []
    // How it was held under the launcher while it went (stilled): the
    // frames its own surface began meanwhile, none of them steps of its
    // walk, left out of the walk's count; where the hold began; and each
    // frame in `shown` that came first after one, so the journal leaves
    // the hold out of its gaps. `heldAt` is -1 while no hold is open.
    // Beside each frame in `resumedAt`, when on the monotonic clock the
    // hold ended, or was told of still open (releasedAt), so a check can
    // see the gap left out is the one across the hold's end; and for a
    // walk, where its clock stood as each hold began and as it ended
    // (walkHolds), so a check can see the clock stood still under the
    // card, by its reading rather than a time.
    property int heldBegun: 0
    property int heldAt: -1
    property var resumedAt: []
    property var releasedAt: []
    property var walkHolds: []
    // Said as a hold opens or ends, so a check hears a walk set off held
    // under the card, before its first step, by the cat's word (say's
    // walkHeld) rather than a wait. Such a report is no step, though it
    // says the walk, so it says it's of the hold (holdSaid), and a check
    // counting steps passes it over. Only a hold's own change says one,
    // never the reset a fresh walk makes (unheld), which would tell of
    // the walk before it.
    property bool holdSaid: false
    function holdsSaid(holds: var): void {
        walkHolds = holds;
        holdSaid = true;
        say();
        holdSaid = false;
    }
    function unheld(): void {
        heldBegun = 0;
        heldAt = -1;
        resumedAt = [];
        releasedAt = [];
        walkHolds = [];
    }
    // Whether a hold under the card is open on the walk's clock.
    function walkHoldOpen(): bool {
        return walkHolds.length > 0 && walkHolds[walkHolds.length - 1].released === null;
    }
    // Where the walk's clock stands, in tenths of a ms, as its steps say.
    function walkClock(): real {
        return Math.round(walker.elapsedTime * 10000) / 10;
    }
    // Whether what it plays was set off by Joel's hand: a drop, a fetch or
    // a chase, or the yarn fading as it's picked up. His hand is the input
    // then, and the card covers none of it, so it's never held, lest it
    // hang where he let it go till the card goes.
    property bool byHand: false
    // How often this screen draws, in ms, as its last walk showed.
    property real frameMs: 1000 / 60
    // The workspace this screen shows, its id and index, so a move
    // between two has it hold its ground through the slide and walk to
    // its new seat (VKCF3Z, 074321bd, 4d18ade4), and the one it showed.
    readonly property var space: {
        void Niri.revision;
        const name = present?.name ?? "";
        const shows = Object.values(Niri.workspaces)
            .find(workspace => workspace.output === name && workspace.is_active);
        return shows ? { id: shows.id, idx: shows.idx } : null;
    }
    property var spaceWas: null
    // The workspace a move between them left, whose windows it walks off
    // going down (Stacked.moves): on from a move cut short mid-slide, the
    // one that move left, whose ground it's still on.
    property var spaceLeft: null
    // The move between workspaces under way (Stacked.moves), the window
    // it goes to once niri says it, and its quarter turn as it climbs.
    property var moving: null
    property var movingTo: null
    property int turn: 0
    // What it's drawn as: a pose of its walk, turned the way it
    // goes and the way it climbs, leaning into a pointer, or the
    // scope's, sitting, asleep or stretching, or swatting after one;
    // in Joel's hand and let go of, as MarginCat.fromHand says.
    readonly property string handed: MarginCat.fromHand(holding, going?.kind === "drop",
        stepped) ?? ""
    readonly property var drawn: handed === "scruffed" ? Theme.pixels.scruffed
        : handed ? MarginCat.turned(Theme.pixels[handed], facing)
        : swatting !== 0 ? MarginCat.swatting(swatting, Theme.pixels)
        : leaning !== 0 ? MarginCat.leaning(leaning, Theme.pixels)
        : pose ? MarginCat.quartered(
            MarginCat.turned(Theme.pixels[drawing] ?? Theme.pixels[pose]
                ?? window.scene.drawing, facing), turn)
        : glancing !== "" ? Theme.pixels[glancing] ?? window.scene.drawing
        : window.scene.drawing
    // Hailed by her puppy as it comes to her with the mail, or looked up at
    // from its seat (the ledge's hails), she glances its way where she
    // sits (MarginCat.glances): for as long as it does and GLANCES ms at
    // the least, so the two are in one scene and her glance is no flicker
    // of her eyes. Never as she plays, goes or sleeps, nor held still.
    readonly property string glancing: MarginCat.glances(ledge.hails || glanced.running,
        ledge.side, still && !ledge.unwatched)
    // Whether it wants every tile it crosses (MarginCat.travels), and as
    // which it wants them.
    readonly property bool travels: MarginCat.travels({
        going: going !== null,
        handsBack,
        moving: moving !== null,
        resting: resting.running,
        holding,
        ranging,
        scouting: ledge.scouts
    })
    property string wantsAs: ""
    // Wanted once the change is done: niri's windows notify as they're
    // wanted, and set it going or moving again inside the change, a
    // binding loop (the GPU rig, 2026-11-13).
    onTravelsChanged: Qt.callLater(wantsTiles)
    // Set as it's destroyed, so a want called later wants nothing.
    property bool gone: false
    function wantsTiles(): void {
        if (gone)
            return;
        if (travels && wantsAs === "") {
            wantsAs = `cat ${named}`;
            Niri.wantTiles(wantsAs, true);
        } else if (!travels && wantsAs !== "") {
            Niri.wantTiles(wantsAs, false);
            wantsAs = "";
        }
    }
    // The window it sits over, wanted by a name of this screen's own beside
    // the one the keys are in (MarginCat.qml's `over`): the shell hears a
    // tile only while something wants it and lets go one nothing follows
    // (Niri.forgetTiles), so as the keys went to another window its seat
    // read as no tile until its rest wanted them all, and what lay beside
    // it took its ground as gone (a real niri, 2026-12-17, nine of eleven
    // window changes: her puppy came back by a drop from the screen's top).
    // None while it's away for a share or the overview, as `over` is; said
    // once the change is done, as its tiles are (wantsTiles).
    readonly property var seatWanted: window.scene.shared || Niri.overview ? null : sat
    onSeatWantedChanged: Qt.callLater(wantsSeat)
    function wantsSeat(): void {
        if (!gone)
            Niri.wantTile(`cat ${named} seat`, seatWanted);
    }

    // Where the keys' column now has it: nowhere, once it's held
    // nowhere a moment (leaving); from
    // nowhere, there at once, since nothing walks in from nowhere;
    // over the same window, carried as its column scrolls, or, its
    // window grown, shrunk or moved up or down under it, on its way
    // there from where it is, as it is where its seat moved a pixel on
    // the way there; and over another, where it is or on to where its
    // walk was going, until the keys rest there a moment (rests), never
    // put anywhere it didn't get to (WCJQSG 2bd7c7c6). niri says the
    // layout again for any window's change, a title's too, so the same
    // seat neither sets a walk off again nor restarts its rest.
    function follow(): void {
        const saw = Tiles.before(seen, seenOn, standsOn(), present?.height);
        seen = tilesOf(space?.id);
        if (Tiles.holds(seen, standsOn(), present?.height))
            seenOn = seen;
        // The keys gone from its column, they haven't rested there.
        if (wanted !== sat)
            seatsSoon.stop();
        // Held, it goes nowhere the keys say, and stays where his hand
        // has it (VKCF3Z, 9ead6710).
        if (holding)
            return;
        // The window it was let go onto gone, it falls again from there.
        if (going === null && landedOn?.id !== null && landedOn?.id !== undefined
            && Niri.windows[landedOn.id] === undefined) {
            drops();
            return;
        }
        if (moving !== null) {
            steer();
            return;
        }
        if (there === null) {
            if (emptied) {
                leaving.stop();
                floors();
            } else if (place !== null) {
                // niri can say the window it sits on, walks to or visits
                // over scrolled wholly off the screen before it says the
                // keys went to the column that scroll brings in, the keys
                // still in that window and its seat gone: the move is
                // taken here, as it would be after (takeMoved), since the
                // next layout holds it no longer. Left, it walked to the
                // keys from where the window had been, over the air
                // (merge-net's gates, 2026-11-26 and 27, the window said
                // at 1276 with the cat at 950), and a walk or a visit
                // there went on over the air. A screen going away takes
                // nothing, since its seats read the screen.
                if (present !== null)
                    takeMoved(saw, false);
                leaving.restart();
            }
            return;
        }
        leaving.stop();
        if (place !== null && going === null && wanted === sat && roams !== null) {
            const hurried = roams;
            roams = null;
            resting.stop();
            walkFrom(hurried, saw);
        } else if (place !== null && standsOn() !== wanted && standsOn() !== null
            && Niri.windows[standsOn()] === undefined) {
            // The window it sat on, or rode, closed under it, which niri
            // takes away at once: it gets off now, never waiting for the
            // keys to rest (VKCF3Z 26038726), and a row of a column falls
            // ahead of the window grown down over it (Joel, 2026-11-14
            // 17:24: "it seems to hang out in the middle then walk
            // across, that is not believable"). niri moves a closing
            // window's tile before it says the window's gone, which sets
            // a ride going first (a nested niri, 2026-11-14).
            resting.stop();
            closedOn = standsOn();
            closedAt = Date.now();
            closedSaw = saw;
            fromClose = true;
            walkFrom(true, saw);
            fromClose = false;
        } else if (place === null || (going === null && wanted === sat)) {
            resting.stop();
            // A floating window moved up or down carries it, as it's
            // dragged; only one grown or shrunk across walks it.
            const reshaped = place !== null && wanted === sat && under !== null
                && column !== null && (Math.abs(column.width - under.width) > 0.5
                    || (!column.floats && Math.abs(column.top - under.top) > 0.5));
            sat = wanted;
            under = column;
            // Back on its own column, it walks there, as it was reshaped
            // or held short of its seat as a scroll caught its walk
            // (heldShortOn), rides with its window from where it's drawn,
            // sits there at once, or lets a ride under way run on
            // (Carried.backOn). The screen is read through `present`, as
            // the cut visit's is, since an event woke this. Where niri's
            // scroll carried it with this window, the window not moved
            // since, it waits for niri's word of the scroll back
            // (seatsSoon).
            const back = Carried.backOn(place, there, {
                wide: size,
                across: present.width,
                riding: carry !== null,
                scrolling: slides(wanted),
                reshaped,
                held: heldShortOn !== null && heldShortOn === wanted,
                carried: Carried.carriedHere(carriedTo, wanted,
                    { tile: column, place, across: present.width })
            });
            // A carry counts once, for the keys' coming back. The wait
            // runs from their coming, not from niri's latest word, a
            // title's too, which would put its seat off for good.
            if (back !== "waits")
                carriedTo = null;
            if (back === "waits" && !seatsSoon.running)
                seatsSoon.start();
            else if (back === "walks")
                walkFrom(true, saw);
            // Its yarn lying by it stays where its window was, its thread
            // held at an edge that's gone from there, so it fades as
            // the window takes the cat off, as it does for any walk.
            if ((back === "rides" || back === "sits") && yarnLies
                && (Math.round(there.x * ratio) !== Math.round(place.x * ratio)
                    || Math.round(there.y * ratio) !== Math.round(place.y * ratio)))
                goes(yarnFades);
            if (back === "rides")
                rideTo(there);
            else if (back === "sits")
                place = there;
        } else if (going !== null && wanted === goingTo) {
            if (Math.round(there.x * ratio) !== Math.round(going.to.x * ratio)
                || Math.round(there.y * ratio) !== Math.round(going.to.y * ratio))
                walkFrom(true, saw);
        } else {
            // Walking still to a window the keys have left, as niri
            // scrolls the strip under it, it stops where it's drawn and
            // rides that window, as it would sitting, rather than walking
            // on to where that window was, over the air. A drop by his
            // hand falls on as it was let go.
            // Caught mid-leap, on a side or on the top it set off from,
            // or carried by a drag or a column moved beside it rather than
            // a scroll, it walks on to that window where niri moved it
            // instead, riding what moved, never held in the air until the
            // keys rest; with no seat left on the screen, it rides that
            // window from where it's drawn (walkOnTo, Carried.caught). A
            // play plays on, as before: a key ends one (stroll), but for
            // a puppy's visit, which ends where niri carries its window
            // away (takeMoved), or as the keys leave that window.
            // The keys gone from the window it visits over end the visit
            // now, in the turn that heard them go, before any move of
            // that window heard in the same turn is taken, not as the
            // scene moves on a turn or two later (endStroll, then sits'
            // beat): one word of niri's can carry both the focus and the
            // move, and a move taken first cut a visit the keys had
            // already ended (margin-cat-plays-on-niri-test.py's column
            // moved past). The visit over, the move catches its walk home
            // or carries it, as it would any walk or seat.
            if (going?.kind === "puppy" && wanted !== sat)
                visitEnds(false);
            takeMoved(saw, true);
            const restarts = going !== null || !resting.running || wanted !== waitingOn;
            if (restarts) {
                // Its wander forgotten a moment later, outside this
                // change of `there`, which forgetting it changes again.
                Qt.callLater(endStroll);
                waitingOn = wanted;
                resting.restart();
            }
        }
    }

    // What niri moved of the window it sits on, walks to or visits over,
    // from the windows it `saw`, taken as Carried.moveTaken says, the keys
    // giving it a seat (`seated`) or none (follow). A visit cut there ends
    // with the puppy fading where it was, and the cat goes with its window
    // as a seated cat does, never left standing on the air where that
    // window was: riding niri's scroll, or there at once as a drag carries
    // it (Carried.visitCut). A window scrolled wholly off the screen gives
    // no seat (MarginCat.sits), so the cat goes as far as niri carries it.
    // A walk caught there holds where it's drawn, standing on that
    // window's top as niri scrolls, or walks on to it (Carried.caught), and
    // a cat held or sitting rides with it (carried).
    function takeMoved(saw: var, seated: bool): void {
        const tiles = tilesOf(space?.id);
        const moved = Carried.moveTaken(saw, tiles, movingAs(seated));
        if (moved?.how === "cuts") {
            // Whether the keys were still on the window it visited over,
            // as the shell had heard them: only a window scrolled wholly
            // off under them cuts a visit so (follow, with no seat), since
            // the keys leaving end it before a move heard with them is
            // taken (follow's last branch).
            cutVisit = { window: moved.on, at: Date.now(), keysOn: wanted === moved.on };
            tell("puppy");
            halt();
            // The screen read through `present`, since an event woke
            // this; follow takes nothing on a screen gone.
            const cut = Carried.visitCut(seat(tile(sat)), place, moved.by,
                { wide: size, across: present.width, scrolling: slides(sat) });
            if (cut?.how === "rides")
                rideTo(cut.to);
            else if (cut !== null)
                place = cut.to;
            return;
        }
        if (moved?.how === "catches") {
            const was = moved.on;
            const top = (saw ?? []).find(one => one.id === was);
            const caught = Carried.caught(drawnAt(), top,
                { wide: size, tall: size, air: air, scrolling: scrolling() });
            if (caught === "holds") {
                halt();
                sat = was;
                heldShortOn = was;
            } else {
                walkOnTo(was, saw);
            }
        }
        if (going === null)
            carried(saw, tiles, seated);
    }
    // What the cat is doing, as Carried.moveTaken reads it.
    function movingAs(seated: bool): var {
        return {
            going: going === null ? null : going.kind || "",
            byHand,
            sat,
            goingTo,
            landed: landedOn,
            seated
        };
    }
    // While it waits for the keys to rest on another column, it stays on
    // the window it sat on wherever niri moves it, as niri scrolls the
    // strip to a column off the screen's edge, never left on the air where
    // that window was or on one it never walked to (Joel, 2026-11-14
    // 17:24: "focusing to a window off the left or right edge"). Its place
    // is where niri says the window will come to rest, off the screen too,
    // and it's drawn on niri's spring from where it was (lag), so it goes
    // with the window as niri draws it. Once the keys rest, it comes back
    // in at that edge (MarginCatStacked.js's walk). Let go, it's carried
    // by the window it landed on, never by `sat`'s (carriedBy). With no
    // seat for the keys, only a scroll carries it (Carried.scrolledOff),
    // never a window gone fullscreen, resized or to another workspace,
    // which it leaves.
    function carried(saw: var, tiles: var, seated: bool): void {
        const moved = Carried.moveTaken(saw, tiles, movingAs(seated));
        if (moved?.how !== "carries" || place === null)
            return;
        rideTo({ x: place.x + moved.by.x, y: place.y + moved.by.y });
        carriedTo = Carried.carriedTo(moved.on, tiles.find(one => one.id === moved.on), place,
            wanted);
    }
    // Where niri's move last carried it while the keys were elsewhere,
    // and with which window (Carried.carriedTo), so the keys back on that
    // window before niri says its scroll back leave it there (follow).
    property var carriedTo: null
    // Whether its place is `to` already, within half a pixel, as a cut
    // puppy visit asks of its seat.
    function placedAt(to: var): bool {
        return place !== null && Math.abs(place.x - to.x) < 0.5
            && Math.abs(place.y - to.y) < 0.5;
    }
    // Whether niri's scroll of its workspace still runs: begun less than
    // its spring's length ago, since niri never says one ended, so an old
    // scroll's word, still on its windows, isn't taken for a new one
    // (MarginCatTiles.js's hears). Heard again with each layout niri
    // sends (onSettledChanged), and with each window niri's own stream
    // says again whole, as a retitle mid-scroll does, layout and all,
    // which only bumps Niri.revision, so each word is dated as near as it
    // can be to when it came. A window the daemon says again keeps its
    // layout while its tile is unchanged (NiriRecords.js), so a window
    // used after a scroll isn't heard as scrolling.
    function scrolling(): bool {
        const now = Date.now();
        scrollHeard = Tiles.hears(scrollHeard, Tiles.told(Niri.windows, space?.id, "ViewMove"),
            now);
        return Tiles.runs(scrollHeard, now, slideMs);
    }
    property var scrollHeard: null
    // Whether niri's spring slides the window `on` as a column beside it
    // opens, closes or resizes ("ColumnMove"), heard as scrolling() hears
    // a scroll. niri draws that move on the spring its scroll rides
    // (modules/niri/home.nix's window-movement), so the cat rides it the
    // same way rather than sitting at once ahead of its window as it
    // slides, which only a drag or a gesture, which niri says no word of,
    // does. Only `on`'s own word counts, since niri puts a column's move on
    // every column it moves (Tiles.heardOf).
    function columnMoving(on: var): bool {
        columnsHeard();
        return Tiles.runs(Tiles.heardOf(columnHeard, on), Date.now(), slideMs);
    }
    // Every window's word of its column's move, heard as each layout
    // comes, with scrolling()'s, so each is dated as near as it can be to
    // when niri said it. Heard only as the cat asked, a word left on a
    // still window was dated then, as a slide just begun, and had the cat
    // ride a full spring to a window long at rest (#7194's round, F4).
    function columnsHeard(): void {
        columnHeard = Tiles.hears(columnHeard, Tiles.told(Niri.windows, space?.id, "ColumnMove"),
            Date.now());
    }
    property var columnHeard: null
    // Whether niri's spring slides the window `on` under the cat: the
    // strip scrolled, or that window's column moved beside another.
    function slides(on: var): bool {
        return scrolling() || columnMoving(on);
    }
    Connections {
        target: Niri

        function onRevisionChanged() {
            window.scrolling();
            window.columnsHeard();
            window.rangesStill();
        }

        function onTilesReadyChanged() {
            window.rangesOnceHeard();
        }

        function onViewDragged(drag) {
            window.dragTold(drag);
        }

        function onSwitchDragged(drag) {
            window.liftTold(drag);
        }
    }
    // A view under his fingers (Joel, 2026-12-14: "when i use my touchpad to
    // move my window over and haven't committed to it yet, the cat stays
    // fixed on the screen instead of staying in the window position it was
    // in"). niri's layouts say where a tile rests, and say nothing while a
    // gesture holds the view, so niri says the drag apart (Niri.viewDragged),
    // and the cat, with all that plays beside it, is drawn that far aside of
    // its place: its place stays its window's rest, as its walks and its
    // rides reckon it. What's kept of the drag (MarginCatCarried.js's
    // dragHeard), how far aside it's drawn now in logical pixels, and
    // whether it's drawn afresh each frame.
    property var dragKept: Carried.undragged()
    property real aside: 0
    property bool dragRuns: false
    // niri's word of a view dragged. Only a tiled window of the workspace
    // this screen shows carries the cat with it (Carried.dragCarries), and
    // only a drag it was carried by from its hold is followed as it's let
    // go, which dragHeard sees to. Never in the overview, where it's away
    // and niri draws the workspace small.
    function dragTold(drag: var): void {
        if (space === null || drag.workspace !== space.id)
            return;
        if (drag.held && (Niri.overview
                || !Carried.dragCarries(Niri.windows, standsOn(), space.id)))
            return;
        const now = Date.now();
        const was = dragKept;
        // His fingers on a view niri's spring was still sliding take it
        // from where it is, which niri's word of how far counts from the
        // rest the cat's place is at: the ride ends without moving it.
        if (drag.held && was.phase !== "held" && carry !== null) {
            carry = null;
            lag = { x: 0, y: 0 };
        }
        dragKept = Carried.dragHeard(was, drag, now, MarginCat.behind(frameMs, "slide"));
        if (dragKept === was)
            return;
        // Under the launcher's card nothing draws a frame beside his keys
        // (stilled): it's put where niri said as each word comes, and at
        // its place as the view is let go, as a ride under the card is.
        if (stilled && !byHand) {
            dragRuns = false;
            if (!drag.held)
                dragKept = Carried.undragged();
            aside = drag.held ? drag.by : 0;
        } else {
            aside = Carried.dragged(dragKept, now, spring);
            dragRuns = Carried.dragMoves(dragKept, now, slideMs);
        }
        say();
    }
    // A drag over: it's drawn at its place again.
    function undrag(): void {
        dragRuns = false;
        if (dragKept.phase === "rests" && aside === 0)
            return;
        dragKept = Carried.undragged();
        aside = 0;
        say();
    }
    FrameAnimation {
        running: window.dragRuns
        onTriggered: {
            const now = Date.now();
            if (Carried.dragMoves(window.dragKept, now, window.slideMs)) {
                window.aside = Carried.dragged(window.dragKept, now, window.spring);
            } else if (window.dragKept.phase === "held") {
                // His fingers stopped: it's where niri last said until
                // niri's next word.
                window.dragRuns = false;
                window.aside = window.dragKept.by;
            } else {
                window.undrag();
            }
        }
    }
    // Workspaces under his fingers (MarginCatCarried.js's liftHeard): all
    // of a workspace goes up or down with it, so whatever the cat stands
    // on, it and all that plays or lies beside it are drawn as far down
    // from its place as niri says the workspace in front is from its
    // rest. Let go, that springs to nought from where it was and as fast,
    // on niri's spring, and the move niri's word of the next workspace
    // sets off runs from rest on the same spring, so the two add to the
    // one slide niri draws. What's kept of it, how far down it's drawn
    // now in logical pixels, and whether it's drawn afresh each frame.
    property var liftKept: Carried.undragged()
    property real lifted: 0
    property bool liftRuns: false
    function liftSet(frame: var): void {
        liftKept = frame.kept;
        lifted = frame.by;
        liftRuns = frame.runs;
    }
    // niri's word of a screen's workspaces dragged. Never in the overview,
    // where it's away; and under the launcher's card, where nothing draws
    // a frame beside his keys, it's put where niri said as each word comes.
    function liftTold(drag: var): void {
        if (space === null || (drag.held && Niri.overview))
            return;
        const now = Date.now();
        const kept = Carried.liftHeard(liftKept, drag, space.id,
            { now, behind: MarginCat.behind(frameMs, "slide") });
        if (kept === null)
            return;
        liftSet(stilled && !byHand ? Carried.dragPut(kept)
            : Carried.dragFrame(kept, now, spring, slideMs));
        say();
    }
    FrameAnimation {
        running: window.liftRuns
        onTriggered: window.liftSet(Carried.dragFrame(window.liftKept, Date.now(),
            window.spring, window.slideMs))
    }
    // What lay or stood beside it as a move to another workspace set off
    // rides off with the workspace it left (Joel, 2026-12-16: "same with
    // the dog & mail &etc"): its yarn, the puppy and what lies on its
    // ledge stay as they were, drawn as far down as niri's slide has
    // carried that workspace (Stacked.leftBy), where a fade had left them
    // standing on the glass as its window went. The slide done, they're
    // out of sight and are dropped. Whether one rides off now, how far
    // down it's drawn, and whether the ground under the ledge slides, by
    // a move or under his fingers, which the ledge holds its row still for.
    // A move begun before the last one's slide was done carries it and what
    // rode off on from where that slide had them (rodeBefore, kept for its
    // plan while it moves; Stacked.ranBefore), where what rode off was
    // dropped on the spot and the ledge put back on the glass to ride off
    // again; moved back to the workspace it left, they ride home and stand
    // where they stood (rodeHome).
    property bool ridesOff: false
    property real rodeOff: 0
    property var rodeBefore: null
    // What a slide between workspaces is read by (Stacked.leftBy, ranBefore).
    function slideAt(): var {
        return { spring: Theme.motion.spring, slowdown: Theme.motion.slowdown,
            height: modelData.height, ratio, before: rodeBefore ?? undefined };
    }
    readonly property bool sliding: ridesOff || liftKept.phase !== "rests"
    onMovingChanged: {
        if (moving === null) {
            rodeAway();
            binds();
        }
    }
    // Her seat to be and the ms till she sits on it (Shown.bound), said to the ledge in the
    // turn she sets off for another window and anew each time her way there is planned
    // again, so her puppy can land by her as she sits; null while she sits or plays, and on
    // a workspace's slide until niri has said her new column. Set after her clock is, never
    // by a binding, which would read that clock every frame. With it go that seat's tile
    // (`column`, as her own is said) and the tops her walk crosses (`tops`, Shown.tops, as
    // her plan had them; null on a workspace's move), for a puppy that follows her in sight,
    // and every tile of her workspace, as seen on the glass (`tiles`, Shown.glass), for one that
    // goes by other tops where her own way is a climb.
    property var bound: null
    property var crossed: null
    // Those tiles whatever she does, sat too, where `bound` is null, and never null: her
    // puppy's first coming goes along the tops from the screen's edge (Joel, 2026-12-16
    // 19:24Z: "the puppy is not racing across the screen, he jumps up and down from the
    // top"). A binding of its own, so it's worked out as a tile moves and not as she does;
    // niri's windows change in place, so it's the scene's `settled` and `Niri.revision` that say
    // one did (as `seatedOn` reads them): without them these were the tiles of her workspace as
    // she came to it, and a way by a window opened, moved or resized since was none (the first
    // real pictures of it, 2026-12-17: a first coming dropped and a going sprang beside a top
    // that reached the edge). At rest the shell hears her own tile and the keys' alone, so the
    // ledge asks for the rest as its puppy means to come or go (`travels`), and `doing.heard`
    // says once they're here.
    readonly property var glass: {
        void window.scene.settled;
        void Niri.revision;
        return Shown.glass(Paths.columns(tilesOf(space?.id), 0), modelData?.width ?? 0);
    }
    function binds(): void {
        const walks = moving === null;
        const said = !walks ? (movingTo === null ? null
            : Shown.bound(moving, mover.elapsedTime * 1000))
            : going === null || going.kind !== undefined || goingTo === sat ? null
                : Shown.bound(going, walker.elapsedTime * 1000);
        bound = said === null ? null : Object.assign(said, {
            column: tile(walks ? goingTo : movingTo), tops: walks ? crossed : null,
            tiles: Shown.glass(Paths.columns(tilesOf(space?.id), 0), modelData.width) });
    }
    // What rides off drawn where the slide has it `t` ms into the move.
    function rodeTo(t: real): void {
        if (!ridesOff)
            return;
        const off = Stacked.leftBy(moving, t, slideAt());
        if (off !== null)
            rodeOff = off;
        else if (Stacked.backHome(moving, slideAt()))
            rodeHome();
        else
            rodeAway();
    }
    // Home with the workspace it left: it stands where it stood, and what
    // its halted play left there goes as a play cut short does.
    // The ledge is told she's back (`doing.back`) before it's told the slide is over, since
    // she reads as moving yet in that turn and her puppy would pack to follow her; it holds
    // until her next move sets off.
    property bool rodeBack: false
    function rodeHome(): void {
        rodeOff = 0;
        rodeBack = true;
        ridesOff = false;
        playCut();
    }
    function rodeAway(): void {
        if (!ridesOff)
            return;
        for (const fade of [puppyFades, yarnFades, yarnWasFades])
            fade.stop();
        puppyAt = yarnAt = yarnWas = null;
        puppyLeft = yarnLeft = yarnWasLeft = 1;
        yarnKept = false;
        rodeOff = 0;
        ridesOff = false;
    }
    readonly property var spring: Object.assign({}, Theme.motion.spring,
        { slowdown: Theme.motion.slowdown })
    readonly property int slideMs: MarginCat.slides(spring)
    // Its place set to `to` as niri's scroll sets off, drawn where it was
    // as niri set it off and closing on `to` on niri's spring
    // (MarginCatCarried.js's rides).
    // Under the launcher's card it's put there at once, as nothing moves
    // under the card (stilled), so the ride draws no frames beside his keys.
    function rideTo(to: var): void {
        if (Launched.up && !byHand) {
            carry = null;
            lag = { x: 0, y: 0 };
            place = to;
            return;
        }
        const now = Date.now();
        // As far into the scroll, or the move of the column it's carried
        // by, as niri says, by the later begin of the two that run
        // (Tiles.slideBegan), rather than an old word left on another
        // window, or a guess at how late it hears of one where niri says
        // nothing or tells of one ended.
        const carrier = Carried.carriedBy(landedOn, sat);
        scrolling();
        columnsHeard();
        const began = Tiles.slideBegan([scrollHeard, Tiles.heardOf(columnHeard, carrier)],
            now, slideMs);
        const behind = MarginCat.behindTold(frameMs, began === null ? null : now - began);
        carry = Carried.rides(carry, place, to, { at: now - behind, spring });
        lag = MarginCat.lags(carry.from, now - carry.at, spring);
        place = to;
    }
    // Where it's drawn: its place, short of it on a ride by its lag.
    function drawnAt(): var {
        return place === null ? null : { x: place.x + lag.x, y: place.y + lag.y };
    }
    // A ride ended where it's drawn, so whatever it does next, a walk, a
    // move or a lift, sets off from there, never from its place a lag on.
    function unride(): void {
        // Where it's drawn is taken before the lag goes and set after, so
        // the report its place's change sends says it drawn there, not a
        // lag on again.
        const at = carry !== null ? drawnAt() : null;
        carry = null;
        lag = { x: 0, y: 0 };
        if (at !== null)
            place = at;
    }
    // The scroll carrying it, while niri's spring runs, and how far from
    // its place that has it drawn now.
    property var carry: null
    property var lag: ({ x: 0, y: 0 })
    // The window it was held short of the seat on, its walk there caught
    // by a scroll, until its next walk sets off or anything halts it, as
    // a move, a leave or a drop does (walks, halt). Named, not a flag, so
    // keys back on another window never read it as held short of theirs.
    property var heldShortOn: null
    // The window niri carried away as it last cut a puppy's visit
    // (takeMoved, Carried.moveTaken), and when on the wall clock, or null
    // for none, which it says in its reports (say). A visit already over
    // rides its window the same way (carried), so a check can't tell the
    // two apart by where the cat goes.
    property var cutVisit: null
    // Under the launcher's card it draws none of the ride, as it draws no
    // walk (stilled, below), apart from one his hand set off, which runs
    // on as his walks do; every other is put at its place as the card
    // comes (rideTo, onStilledChanged).
    FrameAnimation {
        running: window.carry !== null && !(window.stilled && !window.byHand)
        onTriggered: {
            const t = Date.now() - window.carry.at;
            // A clock stepped back ends it too, rather than holding it
            // drawn off its place until the clock comes round again.
            if (t >= window.carry.ends || t < 0) {
                window.carry = null;
                window.lag = { x: 0, y: 0 };
                // Its ride done, it says it's drawn at its place.
                window.say();
            } else {
                window.lag = MarginCat.lags(window.carry.from, t, window.carry.spring);
            }
        }
    }

    // Sets off from where it's drawn to where it'd sit: `hurried`,
    // its seat moved on the way, without turning, thinking or
    // crouching again, or, setting off, after a thought of 150 to
    // 450 ms, so no two walks begin alike; riding what niri moved of
    // the windows it `saw` (MarginCatFalls.js's rides).
    function walkFrom(hurried: bool, saw: var): void {
        walkTo(hurried, saw, there);
    }

    // The window it stands on: the one its walk goes to, walking, or
    // the one it sat on.
    function standsOn(): var {
        return going === null ? sat : goingTo;
    }

    // Whether the window it sat on closed under it a moment ago, and it
    // hasn't walked off since, so the next change of its column, or of its
    // walk's target, is that close's.
    function fallsYet(): bool {
        return closedOn !== null && Date.now() - closedAt < MarginCat.CLOSING;
    }

    // Its workspace emptied, it falls from where it is to the floor
    // below and sits there, crossing only the backdrop; with nowhere
    // to fall from, the shell just started, it's there at once, in the
    // middle of the floor. Said again as niri says the layout, a fall
    // under way or done goes on as it is. It rides nothing: the windows
    // it stood on are gone, not moved.
    function floors(): void {
        const floor = modelData.height - size;
        if (place === null) {
            place = { x: (modelData.width - size) / 2, y: floor };
            return;
        }
        if (moving !== null || (going !== null && Math.abs(going.to.y - floor) < 0.5)
            || (going === null && Math.abs(place.y - floor) < 0.5))
            return;
        resting.stop();
        endStroll();
        // A ride ends where it's drawn first, so the side it's off is
        // where it's seen, not where its window went. Carried off the
        // screen's side with its window (carried), it comes in from the
        // floor past that edge (Stacked.floorsFrom).
        unride();
        const fell = Stacked.floorsFrom(place, {
            height: modelData.height,
            tall: size,
            wide: size,
            across: modelData.width
        });
        if (fell.off !== 0) {
            halt();
            place = fell.from;
        }
        walkTo(true, null, fell.to);
    }

    // A walk on to the window `id`'s seat where niri has it now, riding
    // what moved of the windows it `saw`, rather than to the keys' window,
    // still standing on `id` for what follows; held where it's drawn if
    // that window has no tile here now, or no seat on the screen, as one
    // niri scrolled wholly past its edge, rather than walking on over the
    // air to where it was.
    function walkOnTo(id: var, saw: var): void {
        const onto = tile(id);
        const to = onto === null ? null : seat(onto);
        if (to === null) {
            halt();
            sat = id;
            heldShortOn = id;
            return;
        }
        walkTo(true, saw, to);
        goingTo = id;
        under = onto;
        if (going === null)
            sat = id;
    }

    function walkTo(hurried: bool, saw: var, to: var): void {
        roams = null;
        landedOn = null;
        if (place === null || to === null)
            return;
        const tiles = tilesOf(space?.id);
        const heard = MarginCat.closeHeard({
            on: closedOn,
            at: closedAt,
            saw: closedSaw,
            gone: standsOn() !== null && Niri.windows[standsOn()] === undefined,
            stands: standsOn(),
            seen: saw
        }, Date.now());
        // A walk set off mid-stride strides on from the one drawn, as
        // far into it as it was, easing in again unless it was at its
        // pace; from a stride held on the spot, once it's seen.
        const setOff = Paths.setOffFrom(stepped);
        const from = drawnAt();
        const plan = Stacked.walkAlong(from, { x: to.x, y: to.y }, Object.assign({
            cell,
            grain: pixel,
            ratio,
            wide: size,
            tall: size,
            air: air,
            across: modelData.width,
            pause: 150 + Math.random() * 300,
            slowdown: Theme.motion.slowdown,
            hurried,
            // The way it sits now, so a walk the other way turns it about first.
            facedIn: facing,
            height: modelData.height,
            cols: Paths.columns(tiles, 0),
            before: heard.before ? Paths.columns(heard.before, 0) : null,
            floats: Floats.of(tiles, 0),
            floated: heard.before ? Floats.of(heard.before, 0) : [],
            spring: Theme.motion.spring,
            // The window it stands on gone, until it sits again, or
            // closed a moment ago (MarginCat.closeHeard).
            closed: heard.closed,
            // Gone too where the window over it has grown over it first.
            on: heard.on,
            ahead: MarginCat.behind(frameMs, "resize"),
            frame: frameMs
        }, setOff));
        goingTo = wanted;
        under = column;
        if (!fallsYet())
            closedOn = null;
        if (plan === null) {
            // A play it was in, cut short where it sits, is told as walks says.
            if (going?.kind)
                tell(going.kind);
            halt();
            sat = wanted;
            place = to;
            sits();
            return;
        }
        walks(plan);
    }

    // A walk's `plan` played from where it is, from its first step.
    // A walk's frames are counted from begunAt, read once `going` has
    // set following, so no frame it counts begins unasked.
    function walks(plan: var): void {
        // A play cut short by a walk, as a key ends the puppy's visit, is
        // told as itself, its frames never filed under the walk after it.
        const cut = Boolean(going?.kind) && going.kind !== plan.kind;
        if (cut)
            tell(going.kind);
        const fresh = going === null || cut;
        if (fresh) {
            sayWalked();
            shown = [];
            costs = [];
            unseen = 0;
            unheld();
            steps = 0;
        }
        byHand = false;
        heldShortOn = null;
        // A walk planned again keeps whether the rest set it off, as its
        // seat moving re-plans it; one the rest plans again is so from now.
        walkRested = fresh ? fromRest : walkRested || fromRest;
        walkClosed = fresh ? fromClose : walkClosed || fromClose;
        // Set off before a scroll's spring settled, it walks from where
        // that had it drawn, as its plan does.
        unride();
        going = plan;
        crossed = Shown.tops(plan, Paths.columns(tilesOf(space?.id), 0),
            { wide: size, tall: size, air });
        if (fresh)
            begunAt = window.FramePresentation.framesBegun;
        goes(walker);
        binds();
    }

    // A move `way` workspaces down (1 to the one below) or, under nought, up: it rides the
    // one it leaves off the top going down, or off the bottom going up, as far as niri
    // slides it, and its way to its new seat comes once niri says the new workspace's
    // column (steer).
    function moveTo(way: int, left: var): void {
        landedOn = null;
        // Before its play is halted, which would fade what rides off; on
        // from a slide that isn't done, it and what rides off ride on.
        rodeBefore = moving !== null
            ? Stacked.ranBefore(moving, mover.elapsedTime * 1000, slideAt()) : null;
        if (rodeBefore === null)
            spaceLeft = left;
        rodeBack = false;
        ridesOff = true;
        halt();
        // A close is owned only by the walks it set going.
        closedOn = null;
        resting.stop();
        leaving.stop();
        movingTo = null;
        moving = plan(way, { x: place.x, y: place.y }, null);
        binds();
        sayWalked();
        shown = [];
        costs = [];
        unseen = 0;
        unheld();
        steps = 0;
        begunAt = window.FramePresentation.framesBegun;
        byHand = false;
        goes(mover);
        if (Launched.up)
            rodeAway();
    }

    // A move's plan from `from` to its seat `to` over the new workspace's
    // windows, its floating ones too, and going down the old one's it
    // walks off, or only the slide where `to` is null.
    function plan(way: int, from: var, to: var): var {
        const tiles = tilesOf(space?.id);
        return Stacked.moves(from, to, {
            way,
            wide: size,
            tall: size,
            air: air,
            cell,
            grain: pixel,
            ratio,
            facing,
            across: modelData.width,
            height: modelData.height,
            slowdown: Theme.motion.slowdown,
            spring: Theme.motion.spring,
            ahead: MarginCat.behind(frameMs, "slide"),
            frame: frameMs,
            now: tiles,
            was: Tiles.lowered(tilesOf(spaceLeft), rodeBefore?.off ?? 0),
            before: rodeBefore ?? undefined,
            floats: Floats.of(tiles, 0)
        });
    }

    // Where a move goes as niri says the new workspace's columns: as it
    // holds, or past its hold with no seat yet, its way found again each
    // time niri says any, since none of the hold depends on them, and
    // a seat said late sets off from the hold then (Paths.resumed);
    // once it's on its way, a seat moved or the keys gone to another
    // window cut it short, and it walks on from where it's got to
    // (cut()).
    function steer(): void {
        if (there === null)
            return;
        const t = mover.elapsedTime * 1000;
        const holding = Paths.replans(moving, t, steps > 0);
        const same = Math.round(there.x * ratio) === Math.round(moving.to.x * ratio)
            && Math.round(there.y * ratio) === Math.round(moving.to.y * ratio);
        if (holding || movingTo === null) {
            movingTo = wanted;
            moving = Paths.resumed(plan(moving.way, moving.from, { x: there.x, y: there.y }), t);
            binds();
        } else if (wanted !== movingTo || !same) {
            cut();
        }
    }

    // A move cut short past its hold, the keys gone to another window
    // or its seat moved: on from wherever it's got to, as a walk, so
    // it's never put anywhere it didn't get to (WCJQSG 2bd7c7c6).
    function cut(): void {
        tell("move");
        mover.stop();
        moving = null;
        movingTo = null;
        // No halt(): its pose and facing carry into the walk, never a
        // frame of it sitting between.
        walkFrom(true, null);
    }

    // Done moving, or cut short: it sits where the keys' column has
    // it, at once, or nowhere, as it would have with no move.
    function arrive(): void {
        tell("move");
        mover.stop();
        moving = null;
        movingTo = null;
        turn = 0;
        halt();
        sat = wanted;
        // Its ride done over an empty workspace, it falls to the floor
        // from just over the screen where it rode the old one off the
        // top, or springs up onto it from just under the screen where it
        // rode the old one off the bottom.
        // Off the screen's side, it comes in along the floor at that edge
        // whichever way it rode (floors), never up onto a floor out of sight.
        const aside = place !== null && (place.x + size <= 0 || place.x >= modelData.width);
        if (there === null && emptied && place !== null && place.y >= modelData.height
            && !aside) {
            place = Stacked.risesFrom(place, { height: modelData.height, tall: size });
            goingTo = wanted;
            walks(Stacked.risesOnto(place, {
                cell,
                grain: pixel,
                wide: size,
                tall: size,
                air: air,
                height: modelData.height,
                facing: facing,
                slowdown: Theme.motion.slowdown
            }));
        } else if (there === null && emptied && place !== null) {
            if (!aside)
                place = Stacked.dropsFrom(place, { tall: size });
            floors();
        }
        else
            place = there;
    }

    onSpaceChanged: {
        const was = spaceWas;
        spaceWas = space;
        if (was === null || space === null || was.id === space.id)
            return;
        // A view dragged was the workspace's it left, and workspaces still
        // held as niri says the next in front were let go onto it.
        undrag();
        liftTold(Carried.liftLetGo(liftKept));
        // How many down, since a jump by a workspace's number slides past all between.
        const way = space.idx - was.idx;
        const kept = place === null ? "nowhere" : way === 0 ? "level"
            : window.scene.asleep ? "asleep" : Niri.overview ? "overview"
            : window.scene.shared ? "shared" : "";
        // Which of those kept it from moving, so a test that waits on a
        // move it never made says why (Y2YBTS, 2026-11-14, a0cd2ad5).
        if (Options.reports)
            Report.say(`moves cat ${named} ${JSON.stringify({
                from: was, to: space, way, kept, walking: going !== null,
                moving: moving !== null })}`);
        // A move begun on a move under way holds where it's got to,
        // rather than being put on its seat first.
        if (kept === "")
            moveTo(way, was.id);
        else if (moving !== null)
            arrive();
    }

    // How its walk, move or play (`what`, its kind) reached the
    // screen, in the journal, so one on Joel's screen says whether it
    // kept to its rate: told once niri has answered for the frames
    // still on their way as it sat (Shown.heard).
    function tell(what: string): void {
        if (!window.FramePresentation.available)
            return;
        sayWalked();
        telling = what;
        tellsAt = window.FramePresentation.framesBegun;
        // A hold still open as it ends is left out as well as those past,
        // and counted with them.
        const open = Launched.up && heldAt >= 0 ? heldAt : null;
        tellsBegun = Shown.begun(tellsAt, begunAt, heldBegun, open);
        if (open !== null) {
            resumedAt = resumedAt.concat([shown.length]);
            releasedAt = releasedAt.concat([KeyTimes.now()]);
        }
        tellsStepped = steps;
        tellsPassed = what === "move" ? Shown.entered(moving, mover.elapsedTime * 1000)
            : Shown.entered(going, walker.elapsedTime * 1000);
        answering.restart();
    }
    // The walk waiting to be told, told with the frames heard of so
    // far: once niri has answered for them all, its wait has run out,
    // or another sets off and needs its counts.
    function sayWalked(): void {
        if (telling === "")
            return;
        answering.stop();
        const what = telling;
        telling = "";
        const told = Shown.walked(shown, costs, unseen,
            { begun: tellsBegun, stepped: tellsStepped, what, resumed: resumedAt,
                released: releasedAt, passed: tellsPassed });
        console.info(told.line);
        if (told.said.frames > 10)
            frameMs = told.said.median;
        if (Options.reports)
            Report.say(`${what === "walk" || what === "move" ? "walked" : "played"} cat `
                + `${named} ${JSON.stringify(told.said)}`);
    }
    // Counted among the screens that draw it, so a cat drawn on none
    // keeps still.
    readonly property bool placed: !!place
    onPlacedChanged: window.scene.placedOn += placed ? 1 : -1
    Component.onDestruction: {
        gone = true;
        if (placed)
            window.scene.placedOn -= 1;
        if (wantsAs !== "")
            Niri.wantTiles(wantsAs, false);
        Niri.wantTile(`cat ${named} seat`, null);
    }

    // Every frame of a walk, a move or a play is asked of as it begins,
    // while it isn't held under the launcher, but for what Joel's hand
    // set off. Asked after each answer and at each step, a frame begun
    // before either reached the render thread went unasked: on Joel's
    // screen 30 of 44 walks, moves and plays from 22:00 to 01:30 on
    // 2026-11-22 told 1 to 7 frames fewer than they drew, each waiting
    // out its answers (Shown.follows, its cases in Qt's engine).
    FramePresentation.following: Shown.follows(window.FramePresentation.available,
        going !== null || moving !== null, Launched.up, byHand)
    // Each frame of it as niri showed it or didn't. Once it's done, the
    // answers still to come are only heard: each frame on its way was
    // asked of as it began.
    FramePresentation.onPresented: (frame, at) => {
        restSeen(frame);
        if (going === null && moving === null && telling === "")
            return;
        const heard = Shown.heard(frame, begunAt, telling === "" ? null : tellsAt);
        if (heard.counts) {
            shown.push(at);
            const times = window.FramePresentation.timesOf(frame);
            if (times.rendered > 0 && times.synchronizing > 0)
                costs.push(times.rendered - times.synchronizing);
        }
        answered(heard);
    }
    FramePresentation.onDiscarded: frame => {
        restSeen(frame);
        if (going === null && moving === null && telling === "")
            return;
        const heard = Shown.heard(frame, begunAt, telling === "" ? null : tellsAt);
        if (heard.counts)
            unseen += 1;
        answered(heard);
    }
    // After a frame's answer, `heard` (Shown.heard): the walk told once
    // every frame of it is in.
    function answered(heard: var): void {
        if (heard.ends)
            sayWalked();
    }
    // The longest a walk done waits to hear of its last frames.
    Timer {
        id: answering
        interval: Shown.ANSWERS
        onTriggered: window.sayWalked()
    }

    function halt(): void {
        unride();
        walker.stop();
        going = null;
        // After `going`, whose handler fades the yarn as the play that
        // ends was set off.
        byHand = false;
        heldShortOn = null;
        stepped = null;
        steppedOf = null;
        pose = "";
        drawing = "";
    }

    // A step of a walk or a move, `now` (Paths.frame), taken: its pose,
    // the way it faces and turns, and its place, each set only as it
    // changes; `of` is the walk or move it's a step of.
    function took(now: var, of: var): void {
        steppedOf = of;
        if (now.facing !== facing)
            facing = now.facing;
        if ((now.pose ?? "") !== pose)
            pose = now.pose ?? "";
        if ((now.drawing ?? now.pose ?? "") !== drawing)
            drawing = now.drawing ?? now.pose ?? "";
        if ((now.turn ?? 0) !== turn)
            turn = now.turn ?? 0;
        stepped = now;
        steps += 1;
        place = { x: now.x, y: now.y };
    }

    // A scene's walk done, handing the scene its next beat.
    function sits(): void {
        // Home from next door, or never gone, it wants no tile but its own.
        if (strolled === null && ranged === null)
            ranging = false;
        if (!handsBack)
            return;
        handsBack = false;
        Qt.callLater(window.scene.beat);
    }

    // A stroll ended by its column going or another's taking the
    // keys: its wander is forgotten, and the scene moves on rather
    // than waiting on a walk that's gone.
    function endStroll(): void {
        rangesAnyway.stop();
        ranged = null;
        ranging = false;
        strolled = null;
        roams = null;
        sits();
    }

    // The puppy's visit is his being away, so a key ends it, as does the
    // keys going to another column (follow): the puppy fades where it is
    // and the cat sits from where it's got to, never playing on while he
    // types and wanting every tile. With nowhere to walk to, as niri says
    // its column nowhere for a moment, the visit still ends where it is.
    // With the keys gone to another column, it goes back over the window
    // it sat on, and follow()'s rest sends it on once they rest there, as
    // after any play, never at once to a column the focus passed through.
    // Dozing off is still his being away, so the visit plays on, but for
    // the puppy called to its duty (dutyCalls), which ends it `always`.
    function visitEnds(always: bool): void {
        const home = wanted === sat ? there : seat(tile(sat));
        const cut = going?.kind === "puppy" && (always || window.scene.lively !== "asleep");
        if (cut && !(wanted !== sat && home !== null && placedAt(home))) {
            walkTo(true, null, home);
            if (going !== null && going.kind !== "puppy" && wanted !== sat) {
                goingTo = sat;
                under = tile(sat);
                binds();
            }
        }
        if (cut && going?.kind === "puppy") {
            tell("puppy");
            halt();
        }
    }

    // A stroll's walk, where the scene says, taken only by the screen
    // whose cat sits still over the column the keys are in: a few
    // cells along the margin, then back over it, each with a thought and a
    // crouch as any walk; or, as a key ends the scene (`to` ""),
    // straight back over its column, hurried.
    function stroll(to: string): void {
        if (to === "") {
            // A trip next door still asking where the tops are goes nowhere;
            // one already there keeps every tile until it's home.
            if (ranged !== null) {
                rangesAnyway.stop();
                ranged = null;
                ranging = false;
            }
            handsBack = false;
            visitEnds(false);
            if (strolled !== null) {
                roams = true;
                strolled = null;
            }
            return;
        }
        const refusal = strollsNot(to);
        if (refusal !== "") {
            if (to === "play")
                turnedDown(window.scene.playing?.kind ?? "", refusal);
            return;
        }
        if (to === "column") {
            if (strolled === null)
                return;
            window.scene.strollTaken = true;
            handsBack = true;
            roams = false;
            strolled = null;
            return;
        }
        if (to === "play") {
            play(window.scene.playing);
            return;
        }
        const wandering = window.scene.wandering;
        if (wandering?.across === true) {
            // Next door: it asks for every tile first, since at rest it
            // hears only its own, and sets off once they're heard
            // (rangesOnceHeard), or along its own top if they never are
            // (rangesAnyway). The scene's beat is taken now, and handed
            // back as it sits or as the trip comes to nothing (endStroll).
            window.scene.strollTaken = true;
            handsBack = true;
            ranged = wandering;
            ranging = true;
            rangesAnyway.restart();
            Qt.callLater(rangesOnceHeard);
            return;
        }
        const spot = wandersTo(wandering, null);
        if (spot === null)
            return;
        window.scene.strollTaken = true;
        handsBack = true;
        roams = false;
        strolled = spot;
    }

    // Where a wander goes (Plays.wander): along its own window's top, or,
    // given the columns' `tops`, onto the one beside its own.
    function wandersTo(wandering: var, tops: var): var {
        return Plays.wander({
            seat: seat(column),
            column,
            across: modelData.width,
            keeps: ledge.keeps,
            wide: size,
            step: cell,
            cells: wandering?.cells ?? 0,
            way: wandering?.way ?? 1,
            tops
        });
    }

    // A trip next door sets off once every tile it asked for is heard: its
    // want is said a turn after it's made (wantsTiles), and niri's answer
    // comes later still.
    function rangesOnceHeard(): void {
        if (ranged !== null && wantsAs !== "" && Niri.tilesReady)
            ranges(true);
    }

    // The trip waiting on its tiles, taken: onto the top beside its own
    // where the tiles were `heard` and one is there, else along its own;
    // or nowhere, the scene moving on, where it may no longer stroll or
    // has no room. On its own top after all, it needs no tile but its own.
    function ranges(heard: bool): void {
        const wandering = ranged;
        rangesAnyway.stop();
        ranged = null;
        if (wandering === null)
            return;
        const spot = strollsNot("wander") !== "" ? null
            : wandersTo(wandering, heard ? Paths.columns(tilesOf(space?.id), 0) : null);
        if (spot === null) {
            endStroll();
            return;
        }
        roams = false;
        strolled = spot;
        ranging = !Plays.stands(spot, { wide: size, column, tops: [] });
    }

    // Next door, the top it's on or bound for moved, shrank, rose, fell or
    // went, as niri lays the windows out again: it comes home, walking,
    // rather than sitting on the air where a window was.
    function rangesStill(): void {
        if (!ranging || strolled === null || column === null || !Niri.tilesReady)
            return;
        const tops = Paths.columns(tilesOf(space?.id), 0);
        if (Plays.stands(strolled, { wide: size, column, tops }))
            return;
        roams = false;
        strolled = null;
    }

    // How long a trip next door waits to hear every tile before it goes
    // along its own top instead: a moment, so a daemon slow to answer
    // leaves it a wander rather than a cat sat waiting.
    Timer {
        id: rangesAnyway
        interval: 1000
        onTriggered: window.ranges(false)
    }

    // Why a stroll `to` there is turned down, by the name a turned-down
    // report gives it, or "" where it may stroll: stroll()'s guard itself,
    // so a reason added to it is named as it is.
    function strollsNot(to: string): string {
        if (place === null)
            return "not on this screen";
        if (column === null)
            return "no column";
        if (going !== null)
            return `going ${going.kind || "walking"}`;
        if (resting.running)
            return "resting";
        if (wanted !== sat)
            return "keys elsewhere";
        if (holding)
            return "held";
        // Riding its window on niri's scroll, it sets off on no play or
        // wander till the ride ends, though a walk back still takes it
        // home, never left at a wander's spot off its seat.
        if (carry !== null && to !== "column")
            return "riding";
        return "";
    }

    // A play the scene handed it, turned down, said only for the one a
    // test asked for by name (MarginCat.qml's `asked`), so the case that
    // waited on it names the refusal that held: the puppy a case asked
    // for never came in 45 s, with nothing saying why (2026-11-26). Only
    // the screen the cat sits on says it, since every screen is handed the
    // play and the others' "not on this screen" would read as refusals of
    // a play another screen's cat then plays.
    function turnedDown(kind: string, why: string): void {
        if (Options.reports && place !== null && kind !== "" && window.scene.asked === kind)
            Report.say(`turned cat ${named} ${JSON.stringify({ kind, why })}`);
    }

    // A play that moves it (MarginCatChases.js, which hands MarginCatGames.js
    // its own), or the puppy's visit (MarginCatPuppy.js), `asked` by the
    // scene, its kind and how long it thinks, from where it sits: run on
    // the walker as a walk is, its seat for the walk back where it lands.
    function play(asked: var): void {
        if (asked === null || holding || carry !== null)
            return;
        // The puppy's visit waits while the puppy is beside her with the
        // mail, which is whenever a letter lies and until it has trotted
        // out with its bag after the last, since there is one puppy
        // (MarginCatLedge.qml).
        if (asked.kind === "puppy" && (MarginSays.letters > 0 || ledge.about)) {
            turnedDown(asked.kind, "on duty");
            return;
        }
        const playing = asked.kind === "puppy" ? Puppy.visit(playsFrom(asked.pause))
            : Chases.play(asked.kind, playsFrom(asked.pause));
        if (playing === null) {
            turnedDown(asked.kind, "no room");
            return;
        }
        window.scene.strollTaken = true;
        handsBack = true;
        plays(playing, false);
    }

    // Its yarn by Joel's click on it (VKCF3Z 73c59942; Joel, 2026-11-12:
    // "i want to be able to also use my mouse to engage with my
    // animals."), rolled in where it sits still and awake with none out.
    // No scene's, so no scene waits on it.
    function clicked(): void {
        if (!still || yarnAt !== null || window.scene.asleep || place === null || column === null
            || resting.running || wanted !== sat)
            return;
        plays(Games.fetch(playsFrom(0)), true);
    }

    // A click on its yarn lying by it, on the yarn's `side` (-1 its left,
    // 1 its right): the yarn rolls away from it and the cat goes after it,
    // then sits. Its yarn kept again only once it's done, so a key cutting
    // the chase short fades it where it rolled.
    function batted(side: int): void {
        if (!yarnLies || !still || window.scene.asleep || place === null || column === null
            || resting.running || wanted !== sat)
            return;
        const playing = Games.chase(playsFrom(0), yarnAt, side, Math.random());
        if (playing === null)
            return;
        yarnKept = false;
        plays(playing, true);
    }

    // Picked up by Joel's hand (VKCF3Z 9ead6710; Joel, 2026-11-12: "i want
    // to be able to also use my mouse to engage with my animals."): held by
    // the scruff, still, drawn again only as the pointer moves, with no
    // timer, wherever it was going or playing, a scene's walk handed back;
    // its yarn fades. A press on it dozing or asleep wakes it as any press
    // does, being input. Let go of, it drops (drops()).
    property bool holding: false
    onHoldingChanged: say()
    // What it was last let go onto (Games.drop's `landsOn`, { floats: false }
    // for the floor), which says whether it's over the windows until it
    // next walks, moves or plays; null otherwise.
    property var landedOn: null
    onLandedOnChanged: say()
    function lift(): void {
        if (place === null || moving !== null)
            return;
        halt();
        closedOn = null;
        resting.stop();
        leaving.stop();
        endStroll();
        unpetted();
        landedOn = null;
        holding = true;
        byHand = true;
        // A play's yarn under the card was held fading as halt() ended
        // it, before his hand was on it, so it fades on now he has it.
        if (yarnAt !== null && yarnFades.paused)
            yarnFades.resume();
        else if (yarnAt !== null && !yarnFades.running)
            goes(yarnFades);
    }

    // Held with Joel's hand at `hand`, in the screen's logical pixels.
    function hold(hand: point): void {
        if (!holding || present === null)
            return;
        place = MarginCat.held(hand, {
            cell,
            wide: size,
            tall: size,
            across: present.width,
            height: present.height
        });
    }

    // Let go of, it drops from where his hand had it, then sits there till
    // the keys walk it on.
    function letGo(): void {
        if (!holding)
            return;
        drops();
        holding = false;
    }

    // A drop from where it is (Games.drop) onto what's under it on this
    // screen's workspace, the floating windows too; it stays where it lands,
    // its seat for any change of the windows until the keys move.
    function drops(): void {
        if (place === null || present === null)
            return;
        const tiles = tilesOf(space?.id);
        const playing = Games.drop(Object.assign(playsFrom(0), { air: air }),
            Paths.columns(tiles, 0), Floats.of(tiles, 0));
        plays(playing, true);
        strolled = playing.to;
        landedOn = playing.landsOn ?? { floats: false };
    }

    // Where it plays from, as a play takes it (MarginCatGames.js), thinking
    // `pause` ms.
    function playsFrom(pause: real): var {
        // From where it's drawn, a ride's lag short of its place.
        const at = drawnAt();
        return {
            seat: { x: at.x, y: at.y },
            column,
            across: modelData.width,
            height: modelData.height,
            keeps: ledge.keeps,
            cell,
            grain: pixel,
            wide: size,
            tall: size,
            pause,
            slowdown: Theme.motion.slowdown,
            // The way it sits now, so a play the other way turns it about first.
            facedIn: facing
        };
    }

    // A play, `playing`, run on the walker as a walk is, set off by Joel's
    // `hand` or not.
    function plays(playing: var, hand: bool): void {
        if (playing === null)
            return;
        // Its ride ended where it's drawn, where the play sets off.
        unride();
        closedOn = null;
        roams = null;
        landedOn = null;
        // No longer held short of a seat once it plays, which only the
        // keys back on that seat's window let it do today (heldShortOn).
        heldShortOn = null;
        sayWalked();
        shown = [];
        costs = [];
        unseen = 0;
        unheld();
        steps = 0;
        goingTo = wanted;
        under = column;
        byHand = hand;
        going = playing;
        begunAt = window.FramePresentation.framesBegun;
        goes(walker);
        // Set once it's going, so the seat moving under it is its
        // own walk's end, and sets no walk off.
        if (playing.to.x !== place.x || playing.to.y !== place.y)
            strolled = playing.to;
    }

    // Its yarn where a play has it, or null; and, a key cutting the
    // play short, how much of it is left as it fades where it lay,
    // rather than vanishing. A click's play leaves it lying (`yarnKept`),
    // drawn once and still, with no timer, till a click on it sends it
    // on, or any walk, other play or doze fades it.
    property var yarnAt: null
    property real yarnLeft: 1
    property bool yarnKept: false
    readonly property bool yarnLies: yarnKept && yarnAt !== null && !yarnFades.running
    onYarnLiesChanged: say()
    onGoingChanged: {
        if (!ridesOff)
            playCut();
        if (going === null)
            binds();
    }
    // What a play left beside it goes as it sets off on anything else.
    function playCut(): void {
        if (puppyAt !== null && !puppyFades.running && going?.kind !== "puppy")
            goes(puppyFades);
        if (yarnAt === null || yarnFades.running)
            return;
        if (going !== null && going.kind !== undefined && going.kind !== "chase" && yarnKept
            && going.yarn !== null) {
            // A play with a thing of its own takes the yarn's place at once,
            // so its thing is drawn from its first frame, coming out from
            // behind its edge, while the yarn that lay fades where it lay:
            // neither pops (Joel, 2026-12-14: "I want to make sure that
            // things don't ever just pop into view").
            yarnWas = yarnAt;
            yarnAt = null;
            yarnKept = false;
            yarnWasFades.restart();
        } else if (going === null ? !yarnKept : going.kind === undefined
            || (yarnKept && going.kind !== "chase")) {
            goes(yarnFades);
        }
    }
    // The yarn that lay as a play with its own thing began, and how much
    // of it is left as it fades.
    property var yarnWas: null
    property real yarnWasLeft: 1
    NumberAnimation {
        id: yarnWasFades
        target: window
        property: "yarnWasLeft"
        from: 1
        to: 0
        duration: Theme.motion.short
        onFinished: {
            window.yarnWas = null;
            window.yarnWasLeft = 1;
        }
    }
    NumberAnimation {
        id: yarnFades
        target: window
        property: "yarnLeft"
        from: 1
        to: 0
        duration: Theme.motion.short
        onFinished: {
            window.yarnAt = null;
            window.yarnKept = false;
            window.yarnLeft = 1;
        }
    }

    // The puppy where its visit has it, or null (MarginCatPuppy.js); and,
    // anything cutting the visit short, how much of it is left as it fades
    // where it stood, as the yarn does. It never stays behind its visit.
    property var puppyAt: null
    property real puppyLeft: 1
    readonly property bool puppyShown: puppyAt !== null
    onPuppyShownChanged: say()
    NumberAnimation {
        id: puppyFades
        target: window
        property: "puppyLeft"
        from: 1
        to: 0
        duration: Theme.motion.short
        onFinished: {
            window.puppyAt = null;
            window.puppyLeft = 1;
        }
    }

    Connections {
        target: window.scene

        function onStrollToChanged() {
            window.stroll(window.scene.strollTo);
        }
        function onSettledChanged() {
            window.scrolling();
            window.columnsHeard();
        }
    }

    onThereChanged: follow()

    // Its seat taken, as the keys have rested on its own column with niri
    // moving nothing: a cat waiting where niri's scroll carried it
    // (Carried.backOn's "waits") is sent on as it would have gone at once,
    // so one whose window niri never scrolls back isn't left off its seat.
    // niri's word of the scroll back, come first, has moved it already,
    // and this finds it placed. The keys gone again, it's stopped and the
    // carry kept for when they come back. Held with the keys' rest, as a
    // check that waits on niri's scroll, never on time, holds that.
    Timer {
        id: seatsSoon
        interval: window.scene.restsHeld ? 2147483647 : window.keysRest
        onTriggered: {
            if (window.wanted !== window.sat || window.carriedTo === null)
                return;
            window.carriedTo = null;
            window.follow();
        }
    }

    // Nowhere, once it's held a moment: niri can say a column moving
    // to the keys' as nowhere between two of its events, which gone at
    // once had it vanish and land on the new one with no walk (a
    // builder, 2026-11-12, 2 of 4 runs), and a column truly gone, to
    // fullscreen or another workspace, takes it a moment later.
    Timer {
        id: leaving
        interval: MarginCat.LEAVES
        onTriggered: {
            // Held, not gone, while its column is only told at the screen's
            // foot (Carried.footed): niri's next word seats or restarts it.
            if (window.there !== null || window.emptied
                || Carried.footed(window.column, window.present?.height))
                return;
            window.halt();
            window.closedOn = null;
            window.endStroll();
            resting.stop();
            window.sat = window.wanted;
            window.place = null;
        }
    }

    // Under the launcher's card it holds where it got to and draws
    // nothing: a walk or a move is paused, never skipped ahead, and goes
    // on from there as the card goes, since a paused clock keeps its
    // elapsedTime, and niri isn't asked of its frames meanwhile
    // (following, above). A play off its seat ends as a key ends it, and
    // its walk back is held the same way (MarginCat.qml goes still).
    // Joel's keys are in the launcher then, and each of the cat's frames
    // is one the shell draws beside theirs: on his laptop it drew 10 to
    // 19 minutes an hour while he worked (2026-11-19), one walk running
    // under every round of a lab's keys.
    readonly property bool stilled: Launched.up
    onStilledChanged: {
        // A ride the card comes up over lands at its place at once, as one
        // set off under it does (rideTo), rather than drawing on beneath.
        if (stilled && carry !== null && !byHand) {
            carry = null;
            lag = { x: 0, y: 0 };
            say();
        }
        // A view let go slides no further under the card either, and one
        // still held is where niri last said.
        if (stilled && !byHand && dragRuns) {
            if (dragKept.phase === "held") {
                dragRuns = false;
                aside = dragKept.by;
            } else {
                undrag();
            }
        }
        if (stilled && !byHand && liftRuns)
            liftSet(Carried.dragPut(liftKept));
        // No frame of the slide is asked under the card: they go at once.
        if (stilled && !byHand)
            rodeAway();
        if (stilled && puppyFades.running && !byHand)
            goes(puppyFades);
        // The puppy's fade is never held: it went at once above.
        for (const clock of [walker, mover, yarnFades]) {
            if (stilled && clock.running && !byHand)
                clock.pause();
            else if (!stilled)
                clock.resume();
        }
        if (going === null && moving === null)
            return;
        if (stilled) {
            if (!byHand)
                heldAt = window.FramePresentation.framesBegun;
            // One hold open at a time: goes() may have opened it already,
            // for a walk set off in the same change.
            if (!byHand && going !== null && !walkHoldOpen())
                holdsSaid(walkHolds.concat([{ held: walkClock(), released: null }]));
            return;
        }
        // None open, as for what his hand set off, or a walk set off by
        // another handler of this change once the card had gone.
        if (heldAt < 0)
            return;
        heldBegun += window.FramePresentation.framesBegun - heldAt;
        heldAt = -1;
        resumedAt = resumedAt.concat([shown.length]);
        releasedAt = releasedAt.concat([KeyTimes.now()]);
        const open = walkHolds[walkHolds.length - 1];
        if (going !== null && open !== undefined && open.released === null)
            holdsSaid(walkHolds.slice(0, -1).concat([{ held: open.held, released: walkClock() }]));
    }

    // Sets `clock`, the walker, the mover or the yarn's fading, going
    // from its start; held at once while the launcher's card is up, its
    // frames unasked (following, above), but for what Joel's hand set
    // off. It reads the card itself rather than
    // `stilled`, which another handler of the same change may run before.
    function goes(clock: var): void {
        // Under the card the puppy goes at once, a frame rather than a
        // fade held at full sight beside his keys till the card closes.
        if (clock === puppyFades && Launched.up && !byHand) {
            puppyFades.stop();
            puppyAt = null;
            puppyLeft = 1;
            return;
        }
        clock.restart();
        if (Launched.up && !byHand) {
            clock.pause();
            if (clock !== yarnFades && clock !== puppyFades && heldAt < 0)
                heldAt = window.FramePresentation.framesBegun;
            // A walk planned again under the card restarts its clock, so
            // the hold open on it is read from there, never opened twice.
            if (clock === walker) {
                const closed = walkHoldOpen() ? walkHolds.slice(0, -1) : walkHolds;
                holdsSaid(closed.concat([{ held: walkClock(), released: null }]));
            }
        }
    }

    // Until the keys rest on the column, so a tap along them never
    // sets it walking: as long as its settings say, MarginCat.js's RESTS
    // where they don't.
    readonly property int keysRest: window.scene.settings.rests ?? MarginCat.RESTS
    Timer {
        id: resting
        // Held by a test (MarginCat.qml's holdRests) at the longest a
        // Timer waits; Qt starts a running Timer again as its interval
        // changes, so let go, the rest runs whole from then.
        interval: window.scene.restsHeld ? 2147483647 : window.keysRest
        onTriggered: {
            window.fromRest = true;
            window.walkFrom(false, null);
            window.fromRest = false;
        }
    }
    // Whether the walk under way was set off by the keys resting, rather
    // than hurried by something else, so a check sees by the shell's own
    // word, not a time, that it waited out their rest; and whether the
    // rest is setting one off now, as walks() hears it.
    property bool walkRested: false
    property bool fromRest: false
    // And whether the window it stood on closing set it off, in the turn
    // niri said so, so a check sees it got off at once by the shell's own
    // word rather than by any later change of its column.
    property bool walkClosed: false
    property bool fromClose: false

    // A step each time the screen draws, at whatever rate it draws,
    // and none once it sits.
    FrameAnimation {
        id: walker
        onTriggered: {
            const [t0, m0] = [KeyTimes.now(), Heap.standing().madeInAll];
            try {
                walker.stepped();
            } finally {
                Probe.add("cat walk frame", KeyTimes.now() - t0, Heap.standing().madeInAll - m0);
            }
        }
        function stepped(): void {
            const t = walker.elapsedTime * 1000;
            const kind = window.going.kind;
            const now = kind === undefined ? Paths.frame(window.going, t)
                : Games.frame(window.going, t);
            if (kind !== undefined && !yarnFades.running)
                window.yarnAt = now.yarn;
            if (kind !== undefined && !puppyFades.running)
                window.puppyAt = Puppy.frame(window.going, t);
            if (now.done) {
                // A click's play leaves its yarn lying where it ends.
                if (window.yarnAt !== null && !yarnFades.running)
                    window.yarnKept = true;
                window.tell(kind ?? "walk");
                window.halt();
                // Off the window that closed under it, the close is done.
                window.closedOn = null;
                window.sat = window.goingTo;
                // Where its walk took it, which is its seat unless the keys
                // went elsewhere on the way, whose seat it walks to once
                // they rest there.
                window.place = { x: now.x, y: now.y };
                window.sits();
                return;
            }
            window.took(now, window.going);
        }
    }

    // A step of a move each time the screen draws, as the walker's.
    FrameAnimation {
        id: mover
        onTriggered: {
            const [t0, m0] = [KeyTimes.now(), Heap.standing().madeInAll];
            try {
                mover.stepped();
            } finally {
                Probe.add("cat move frame", KeyTimes.now() - t0, Heap.standing().madeInAll - m0);
            }
        }
        function stepped(): void {
            const t = mover.elapsedTime * 1000;
            window.rodeTo(t);
            const now = Paths.frame(window.moving, t);
            // A hold with no seat yet holds on a moment for one niri
            // says late (Paths.holdsOn), where it is, rather than going
            // and coming back with no walk; with none by then, or on an
            // empty workspace, it arrives, where it falls to the floor.
            const waits = window.movingTo === null && !window.emptied
                && Paths.holdsOn(window.moving, t);
            if (!waits && (now.done
                || (now.beat !== window.moving.beats[0].name && window.movingTo === null))) {
                window.arrive();
                return;
            }
            if (!now.done)
                window.took(now, window.moving);
        }
    }

    // A window's tile where it's on this screen's shown workspace
    // (MarginCatTiles.js); null while the screen is null or gone, as
    // Variants leaves it a moment as screens come and go (Joel's shell,
    // 2026-11-12 20:11, "Cannot read property 'name' of null").
    function tile(id: var): var {
        return present === null ? null
            : Tiles.tile(Niri.windows, Niri.workspaces, present.name, id);
    }

    // The tiles of a workspace's windows, as Paths.columns takes them.
    function tilesOf(workspaceId: var): var {
        return Tiles.of(Niri.windows, workspaceId);
    }

    // Nowhere over no column, or on a screen going away, whose width
    // is null (vm-screens-keep-the-launcher, "Cannot read property
    // 'width' of null", 4 runs of 4 on 2026-11-12); nor over a tile
    // niri tells at the screen's foot, as it tells a window taken into
    // a column for a moment, the row over it not shrunk yet (Joel,
    // 2026-12-16 06:19Z: "i still see the cat climbing up the side of
    // the screen instead of the window often": it rode that word to
    // the floor and climbed back by the column's side at the edge).
    function seat(over: var): var {
        if (!over || present === null)
            return null;
        return MarginCat.sits({
            column: over,
            // The screen's, since the window's own is 0 until it's shown.
            across: present.width,
            down: present.height,
            corner: ledge.corner,
            wide: size,
            tall: size,
            air: air
        });
    }

    // Her glance at her puppy holds from its hail (glancing).
    Timer {
        id: glanced

        interval: MarginCat.GLANCES
    }
    Connections {
        function onHailsChanged() {
            if (ledge.hails)
                glanced.restart();
        }

        target: ledge
    }

    // What lies on the ledge beside it (MarginCatLedge.qml): a letter for
    // each thing that's for Joel, and the puppy that brings them with its
    // bag, there for as long as one lies, where it sits on this screen. It says
    // the corner the made things stand in, which its seat keeps off
    // (seat), and what it keeps off as it plays (playsFrom, stroll).
    MarginCatLedge {
        id: ledge

        anchors.fill: parent
        // What lies beside her goes aside with her as a gesture drags her
        // window's view, and rides her window with her as niri scrolls it,
        // her lag short of where it's laid and rounded as she's drawn, so
        // it's a piece with her to the pixel (Letters.reads; Joel,
        // 2026-12-16 06:19Z: "same with the dog & mail &etc").
        transform: Translate {
            x: window.snapped(window.aside) + (window.place
                ? window.snapped(window.place.x + window.lag.x) - window.snapped(window.place.x)
                : 0)
            y: window.snapped(window.lifted + window.rodeOff) + (window.place
                ? window.snapped(window.place.y + window.lag.y) - window.snapped(window.place.y)
                : 0)
        }
        pixel: window.pixel
        ratio: window.ratio
        wide: window.size
        across: window.present?.width ?? 0
        // Her seat on her window, or on the floor of an empty workspace.
        // Whether it's emptied is read before where she is: as a screen
        // comes, the first read works it out, which sets her on its floor
        // (follow()), at once under the launcher's card, and a place read
        // before that would be worked out again inside its own change, a
        // binding loop Qt warns of and leaves at the place she was
        // (vm-screens-keep-the-launcher, 2026-12-14).
        home: {
            const emptied = window.emptied;
            return window.seat(window.seatedOn) ?? Letters.floor(window.place, {
                emptied,
                still: window.going === null && window.moving === null,
                height: window.present?.height ?? 0,
                tall: window.size
            });
        }
        column: window.seatedOn
        // The tile of the window its seat is counted from, as niri's layout
        // says it with its id, null where `seatedOn` is: `sat` read once
        // and the tile taken from it, so the two are never read apart.
        sat: {
            void window.scene.settled;
            void Niri.revision;
            const id = window.sat;
            if (window.scene.shared || Niri.overview || window.tile(id) === null)
                return null;
            return window.tilesOf(Niri.windows[id].workspace_id).find(one => one.id === id) ?? null;
        }
        doing: ({
            place: window.place,
            sitting: window.going === null,
            // On a walk to a seat and not at play: the puppy packs as she sets off.
            walking: window.going !== null && window.going.kind === undefined,
            departing: window.departing,
            bound: window.bound,
            tiles: window.glass,
            heard: window.wantsAs !== "" && Niri.tilesReady,
            moving: window.moving !== null,
            held: window.holding,
            landed: window.landedOn !== null,
            riding: window.carry !== null,
            // Her own window moved with her on it and she's on the ride
            // that opens her walk to her seat there, at its place each
            // frame: the row beside her goes with it (the ledge's rides()).
            borne: Shown.borne(window.going, window.stepped, window.steppedOf),
            sliding: window.sliding,
            back: window.rodeBack
        })
        carded: window.stilled
        visited: window.puppyAt !== null
        unwatched: window.scene.lively === "still" || window.scene.lively === "asleep"
        onChanged: window.say()
        // Its yarn lying where the row comes to lie fades, as it does for
        // any walk, so nothing it plays with is left on a letter.
        onKeepsChanged: {
            if (window.yarnLies && Letters.covers(keeps, window.yarnAt.x, window.size))
                window.goes(yarnFades);
        }
    }
    // The puppy called to its duty mid-visit, by a letter for him, ends the
    // visit as a key does, asleep or not, and the scene moves on: it fades
    // where it played, and trots in along her top with the mail.
    readonly property bool dutyCalls: MarginSays.letters > 0
    onDutyCallsChanged: {
        if (!dutyCalls || going?.kind !== "puppy")
            return;
        visitEnds(true);
        if (going === null)
            sits();
    }

    Counted { name: `cat ${window.named}` }

    screen: modelData
    // A place is undefined, not null, while a binding works it out
    // again, so both are nowhere (Joel's shell, 2026-11-12: "Cannot
    // read property 'x' of undefined").
    visible: !!place && window.scene.drawing.length > 0
    anchors.top: true
    anchors.left: true
    anchors.right: true
    // The screen's height, as it gets about the windows below, even at
    // rest: grown only as a move set off, its first frames waited on
    // niri's new size, so its ride began out of sight and showed only as
    // it ended (the GPU rig, 2026-11-13: 141, 331, then 801 px down).
    // Only its own cells take the pointer, and Qt draws it only as it moves.
    // Its screen is null or gone for a moment as the screen goes, and the
    // binding reads it again then (vm-screens-keep-the-launcher, 2026-11-15
    // and 2026-11-17), so it reads the screen only while it's listed.
    implicitHeight: present?.height ?? 0
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"
    // Under the corner's things, the launcher and notices, on Overlay, so
    // it never hides one (VKCF3Z, 3d799798); and under the windows,
    // but on a floating one's top over them (MarginCat.above). It leaves
    // that seat on a walk to another window or a move between workspaces.
    // Its seat is read as niri has it now, not as it was when it set off:
    // a window opened tiled and made floating as it walked there is a
    // floating one by the time it sits (a nested niri, 2026-11-15). Not
    // named `leaving`, the timer's id, which a bare name finds first. Held, and as it falls
    // from his hand, it's over them all, then as what it landed on says (MarginCat.inFront);
    // its first frame let go, before its first step, still falls.
    readonly property bool departing: moving !== null || (going !== null && goingTo !== sat)
    readonly property var seatedOn: {
        void window.scene.settled;
        void Niri.revision;
        return window.scene.shared || Niri.overview ? null : tile(sat);
    }
    // Over them too on each leg of a walk aboard a floating window, onto
    // it, along it or off it, from that leg's first drawing to its end;
    // and as she falls from a row closed under her, and as long as the row
    // beside her falls, in front of the window niri grows into the place.
    readonly property bool above: MarginCat.inFront({
        holds: holding,
        falls: going?.kind === "drop" && (stepped === null || stepped.beat === "falls"),
        rowFalls: ledge.fall !== null,
        landed: landedOn,
        seat: seatedOn,
        leaving: departing,
        aboard: stepped?.aboard
    })
    onAboveChanged: say()
    WlrLayershell.layer: above ? WlrLayer.Top : WlrLayer.Bottom
    WlrLayershell.namespace: "cat"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    // Only its own cells take the pointer, to be petted, so the gap
    // around it stays the windows' and a click beside it reaches them.
    mask: Region {
        item: cat

        Region {
            item: yarnHit
            intersection: Intersection.Combine
        }
    }

    // The pointer over it at `at`, in the screen's pixels, `across` its
    // cells: one that moved onto it as it sat still starts a pet.
    function felt(at: point, across: real): void {
        const rested = still && stillSince >= 0 ? KeyTimes.now() - stillSince : -1;
        const moved = MarginCat.strokes(pointer, at, rested);
        // As the pointer comes onto it and as it strokes it, it says how
        // long it had rested and where the pointer was, so a test that
        // finds it leaning on a pointer it came to under can say why.
        if (Options.reports && (pointer === null || moved))
            Report.say(`feels cat ${named} ${JSON.stringify({
                was: pointer,
                at: { x: at.x, y: at.y },
                rested: rested,
                strokes: moved,
                reach: window.implicitHeight
            })}`);
        pointer = { x: at.x, y: at.y };
        window.across = across;
        if (moved && leaning === 0 && !petting.running) {
            leaningTo = MarginCat.leansTo(across, size);
            petting.restart();
        } else if (leaning !== 0) {
            petting.stop();
        }
    }

    // The pointer gone from it: a pet not yet come never comes, though
    // one that only crossed it may have it swat after it, and a lean is
    // held a moment before it sits again. A swat under way plays out.
    function unfelt(): void {
        pointer = null;
        if (swatting !== 0)
            return;
        const crossed = leaning === 0 && petting.running && still;
        if (leaning !== 0) {
            petting.restart();
        } else if (MarginCat.swats(crossed, Date.now() - swattedAt, window.scene.asleep,
            Math.random())) {
            swatting = MarginCat.leansTo(across, size);
            swattedAt = Date.now();
            petting.restart();
        } else {
            petting.stop();
        }
    }

    // No pet coming, no lean and no swat, as it sets off or dozes.
    function unpetted(): void {
        petting.stop();
        leaning = 0;
        swatting = 0;
    }

    // Its one timer for a pet and a swat: run only while a pointer comes
    // onto it or leaves it, and for a swat's paw, never at rest.
    Timer {
        id: petting
        interval: window.swatting !== 0 ? MarginCat.SWATS
            : window.leaning === 0 ? MarginCat.PETS : MarginCat.PETTED
        onTriggered: {
            if (window.swatting !== 0)
                window.swatting = 0;
            else if (window.leaning !== 0)
                window.leaning = 0;
            else if (hand.hovered && window.still && !window.scene.asleep)
                window.leaning = window.leaningTo;
        }
    }

    // Where it sits, or that it's nowhere, for a test to read.
    // It says the column it saw too, so a test that finds it nowhere
    // says why, and its drawing's pixels in the screen's, how many of
    // them are its coat's and that coat's hue, so one
    // can count them on the screen. On a walk it says each frame's
    // step, its time since it set off, beat and pose, so a test can
    // see a frame dropped or a stride out of step.
    function say(): void {
        if (!Options.reports)
            return;
        // The word of its column's move that the window carrying it has
        // itself, read as rideTo reads it (Tiles.heardOf), never
        // columnHeard.at, which is the latest begin of any column niri moved.
        const columnBegan = Tiles.heardOf(window.columnHeard,
            Carried.carriedBy(window.landedOn, window.sat)).at;
        const at = !place ? "nowhere" : JSON.stringify({
            x: place.x,
            y: place.y,
            // Where it's drawn, behind its place as a scroll carries it.
            // and aside of it as far as a gesture drags its window's view.
            drawn: { x: place.x + lag.x + aside, y: place.y + lag.y + lifted },
            aside,
            lifted,
            size: window.size,
            air: window.air,
            // A cell of its ways, in logical pixels, which its air is only where the gap has room.
            step: window.cell,
            // Each of its drawing's pixels, in the screen's, and how many across.
            cell: Math.round(window.pixel * window.ratio),
            cells: window.drawn.length,
            lit: window.drawn.join("").split("#").length - 1,
            hue: `${Theme.voice}`,
            pose: window.scene.posed,
            strolling: handsBack || strolled !== null,
            window: sat,
            // Whether it asks to be over the windows, which niri takes
            // only once its surface is next drawn, and what that's from.
            above: window.above,
            seat: seatedOn,
            departing: departing,
            asleep: window.scene.asleep,
            stretching: window.scene.stretching,
            leaning: window.leaning,
            swatting: window.swatting,
            held: window.holding,
            // Whether its rest has begun, from which a pet may come; not
            // `resting`, the pause before it sets off on a walk.
            restBegun: window.stillSince >= 0,
            // How long before this niri's newest scroll began, as the cat
            // dated it, null for none, and how long niri's spring takes,
            // so a check can tell a cat put on its seat at once since it
            // heard of a scroll already done from one that missed it;
            // and when on the wall clock that scroll began, so it can
            // tell which scroll it was.
            scrolled: (window.scrollHeard?.at ?? null) === null ? null
                : Math.round(Date.now() - window.scrollHeard.at),
            scrollBegan: window.scrollHeard?.at ?? null,
            // When on the wall clock niri began moving the column of the
            // window it's carried by, as the cat dated it, null for none, so
            // a check can tell which move a ride or a seat at once came of,
            // as scrollBegan tells which scroll.
            columnBegan: columnBegan,
            // How long before this that move began, null for none, so a
            // check can tell a cat put on its seat at once since it heard of
            // a column's move already done from one that missed it under
            // way, as `scrolled` tells of a scroll.
            columnMoved: columnBegan === null ? null : Math.round(Date.now() - columnBegan),
            slides: window.slideMs,
            // The window whose carrying away last cut a puppy's visit,
            // when, and whether the keys were on it as the shell had heard
            // them, null for none, so a check can tell a ride that cut a
            // visit from one after a visit already over.
            cutVisit: window.cutVisit,
            // Whether it's held still under the launcher's card, which
            // what Joel's hand set off never is.
            stilled: window.stilled && !window.byHand,
            // Whether a walk is under way with its hold under the card
            // open, a walk set off there held before it takes a step.
            walkHeld: going !== null && walkHoldOpen(),
            // Whether a hold opening or ending said this, not a step.
            holdSaid: window.holdSaid,
            landed: window.landedOn,
            yarn: yarnLies ? { x: yarnAt.x, y: yarnAt.y } : null,
            // Whether the puppy's drawn, visiting or fading where a key
            // cut its visit short, which `walk` stops saying once it sits.
            puppy: puppyShown,
            // How many of its cells are lit, so a check sees it drawn in the
            // theme's cells, not only placed.
            puppyLit: window.puppyDrawn.join("").split("#").length - 1,
            // What lies beside it: how many letters, where, and the puppy
            // with the mail, its pose and whether it offers him one
            // (Letters.said).
            ledge: ledge.says(),
            walk: going === null || stepped === null ? null : {
                t: walkClock(),
                rested: window.walkRested,
                closed: window.walkClosed,
                // Where its clock stood as each hold under the card began
                // and ended, null while one is open.
                holds: window.walkHolds,
                // When it ends on the same clock, so a check can tell where
                // its undrawn last frames would have had the puppy.
                ends: Math.round(going.ends * 10) / 10,
                beat: stepped.beat,
                pose: stepped.pose,
                facing: stepped.facing,
                stride: going.stride,
                to: going.to.x,
                beats: going.beats.map(beat => beat.name),
                play: going.kind ?? null,
                yarn: yarnAt,
                puppy: puppyAt
            },
            move: moving === null || stepped === null ? null : {
                t: Math.round(mover.elapsedTime * 10000) / 10,
                beat: stepped.beat,
                pose: stepped.pose,
                turn: stepped.turn,
                facing: stepped.facing,
                way: moving.way,
                beats: moving.beats.map(beat => beat.name),
                // How far niri's slide still has its ground off
                // where its way lies, so a check can tell a ride
                // from a jump.
                carried: Math.round((stepped.carried ?? 0) * 10) / 10
            },
            // The layer's height, the screen's while it has one and 0
            // as it goes, so a check can tell a place below it from one
            // on it.
            reach: window.implicitHeight
        });
        Report.say(`sits cat ${named} ${at} over ${JSON.stringify(column)}`);
    }
    onPlaceChanged: say()
    onColumnChanged: say()
    // A new scale can leave its logical place and size as they were
    // while its cells take more device pixels, so it says so too.
    onRatioChanged: say()
    readonly property bool asleep: window.scene.asleep
    onAsleepChanged: {
        if (asleep)
            unpetted();
        if (asleep && yarnLies)
            goes(yarnFades);
        say();
    }
    readonly property bool stretching: window.scene.stretching
    onStretchingChanged: say()
    // A scene's pose changes nothing of its place, so it says so too.
    readonly property string posed: window.scene.posed
    onPosedChanged: say()
    // One still as it's made rests from there, since still's first value
    // calls no onStillChanged. On a nested niri's start it comes to be
    // still only after it's made, so a pet reaches it either way there
    // (2026-11-24); this is for a screen where it's still from the first.
    Component.onCompleted: {
        follow();
        if (still)
            rests();
        say();
    }

    Item {
        id: cat

        // Over its yarn and the puppy where a play brings them together, so
        // the paws it lands on the yarn with are on it, not under its thread.
        z: 1

        // On the screen's own pixels, so every cell's edge is sharp,
        // a hop's height too.
        x: window.place ? Math.round((window.place.x + window.lag.x) * window.ratio)
            / window.ratio + window.snapped(window.aside) : 0
        // Held inside the margin, but on a move down, carried up off it
        // and climbing back: its ink inside, so in a leap from a seat on
        // the screen its square goes over the screen's top by the rows its
        // drawing leaves clear there, and a leap in a gap no deeper than
        // it is tall still rises (Joel, 2026-12-14: "the cat's jump looks
        // very low").
        y: window.snapped(window.lifted) + (!window.place ? 0
            : window.moving !== null
            ? Math.round(window.place.y * window.ratio) / window.ratio
            : Math.round(MarginCat.drawnDown(window.place.y + window.lag.y,
                window.height - window.size,
                MarginCat.over(window.handed ? "" : window.pose || window.scene.posed,
                    window.drawn, window.stepped?.clears === true),
                window.pixel) * window.ratio) / window.ratio)
        width: window.size
        height: window.size

        // The pointer over its cells, which never changes its shape.
        HoverHandler {
            id: hand

            onHoveredChanged: hovered ? window.felt(point.scenePosition, point.position.x)
                : window.unfelt()
            onPointChanged: {
                if (hovered)
                    window.felt(point.scenePosition, point.position.x);
            }
        }

        // A click on it drops its yarn in.
        TapHandler {
            onTapped: window.clicked()
        }

        // A press on it that moves 4 px picks it up, and letting go drops
        // it. Only its cells take the press; the press's own grab carries
        // the pointer's moves and its release wherever it goes after. Never
        // while the launcher or a notice is in front, which take the press
        // over it on Overlay.
        DragHandler {
            target: null
            dragThreshold: MarginCat.LIFTS
            enabled: window.moving === null && window.placed
            onActiveChanged: active ? window.lift() : window.letGo()
            onCentroidChanged: {
                if (active)
                    window.hold(centroid.scenePosition);
            }
        }

        Changing {
            rows: window.drawn
        }
    }

    // A drawing that changes, the cat's and each thing's that plays beside
    // it, in the cat's shades and at its cells' size: the last dozen it
    // showed kept laid, so a walk's drawings come round at no cost
    // (PixelCells.qml; Joel's laptop, 2026-12-18: a walk took half the
    // shell's own thread making its cells again at each drawing).
    component Changing: PixelCells {
        tones: Theme.tone
        other: Theme.voice
        cell: window.pixel
    }

    // A drawing's runs of one shade, each a rectangle in the shade its
    // letter names, for a drawing that never changes: a square of the
    // yarn's thread.
    component Shades: Repeater {
        Rectangle {
            required property var modelData

            x: modelData.x * window.pixel
            y: modelData.y * window.pixel
            width: modelData.across * window.pixel
            height: window.pixel
            antialiasing: false
            color: Theme.tone[modelData.tone] ?? Theme.voice
        }
    }

    // Its ball of yarn and the puppy, where a play has them, in the cat's
    // own cells and shades, on the screen's own pixels as the cat is. The
    // puppy is drawn only within its room, which ends at the screen's edge
    // wherever it comes from behind one (MarginCatPuppy.comes), and over
    // the screen's top it drops in by; the yarn and the butterfly over
    // the whole screen, which only its edge cuts (Joel, 2026-12-16:
    // "disappearing at a window edge instead of a screen edge").
    Companion {
        at: window.yarnWas
        remains: window.yarnWasLeft
        drawn: window.yarnWasDrawn
    }
    Companion {
        at: window.yarnAt
        remains: window.yarnLeft
        drawn: window.yarnDrawn
    }
    Companion {
        at: window.puppyAt
        remains: window.puppyLeft
        drawn: window.puppyDrawn
    }

    // One of them, `at` where its play has it, what `remains` of it as it fades
    // and `drawn` in its pose's cells.
    component Companion: Item {
        id: companion

        required property var at
        required property real remains
        required property var drawn
        // Where its thread lies, the yarn's alone, once it's sent off:
        // along the ground from the end the cat holds to under the ball's
        // middle, and, the ball over its window's side, down that side to
        // the ball (MarginCatYarn.js's lay and laid).
        readonly property bool threaded: at !== null && at.thread !== undefined
        readonly property var thread: threaded
            ? Yarn.laid(at.thread, window.snapped) : { x: 0, width: 0, fromRight: false }
        readonly property var hangs: threaded ? at.thread.hangs : null

        x: at ? window.snapped(at.within.left) : 0
        width: at ? window.snapped(at.within.right) - window.snapped(at.within.left) : 0
        height: parent.height
        clip: true
        // With its room, as far aside as a gesture drags the cat's window
        // and as far down as one drags its workspace, or niri slides the
        // one it left.
        transform: Translate {
            x: window.snapped(window.aside)
            y: window.snapped(window.lifted + window.rodeOff)
        }
        opacity: remains
        visible: at !== null

        // The yarn's thread, lying from the end the cat holds to the ball,
        // so it's as long as the ball has rolled (Joel, 2026-12-14: "having
        // a trailing string that stsays the same length makes no sense").
        // Squares of the theme's thread are laid once along the screen from
        // the held end, where they stay, and only what's seen of them
        // changes as the ball rolls: one item moves a step, and a roll
        // builds nothing.
        Loader {
            active: companion.threaded
            x: companion.thread.x - companion.x
            y: companion.threaded ? window.snapped(companion.at.thread.y) : 0
            width: companion.thread.width
            height: window.size
            clip: true

            sourceComponent: Item {
                Item {
                    // The held edge, which the squares are laid from.
                    x: companion.thread.fromRight ? companion.thread.width : 0

                    Repeater {
                        model: Math.ceil(companion.width / window.size)

                        Item {
                            required property int index

                            x: (companion.thread.fromRight ? -(index + 1) : index) * window.size
                            width: window.size
                            height: window.size

                            Shades {
                                model: window.threadShades
                            }
                        }
                    }
                }
            }
        }

        // Its thread where it hangs down its window's side to the ball, as
        // the ball falls and unwinds (Joel, 2026-12-16: "it should unravel
        // and disappear off the edge of the window down to the bottom of
        // the screen"): the same squares turned a quarter, so the thread
        // runs down their left, laid from where it leaves the ground.
        Loader {
            active: companion.hangs !== null
            x: companion.hangs ? window.snapped(companion.hangs.x) - companion.x
                - Yarn.THICK * window.pixel / 2 : 0
            y: companion.hangs ? window.snapped(companion.hangs.from) : 0
            width: window.size
            height: companion.hangs
                ? Math.max(0, window.snapped(companion.hangs.to) - y) : 0
            clip: true

            sourceComponent: Item {
                Repeater {
                    model: Math.ceil(companion.height / window.size)

                    Item {
                        required property int index

                        y: index * window.size
                        width: window.size
                        height: window.size
                        rotation: 90

                        Shades {
                            model: window.threadShades
                        }
                    }
                }
            }
        }

        Item {
            x: companion.at ? window.snapped(companion.at.x) - companion.x : 0
            y: companion.at ? window.snapped(companion.at.y) : 0
            width: window.size
            height: window.size

            Changing {
                rows: companion.drawn
            }
        }
    }

    // Where the yarn lying by it takes a click, on its cells only while
    // it lies there, so they leave the input region as its fade ends.
    Item {
        id: yarnHit

        x: window.yarnAt ? window.snapped(window.yarnAt.x) + window.snapped(window.aside) : 0
        y: window.yarnAt ? window.snapped(window.yarnAt.y)
            + window.snapped(window.lifted + window.rodeOff) : 0
        width: window.yarnKept && window.yarnAt !== null ? window.size : 0
        height: width

        TapHandler {
            onTapped: eventPoint => window.batted(eventPoint.position.x < window.size / 2 ? -1 : 1)
        }
    }

    // The yarn's drawing, built again only as its pose or facing changes,
    // never each frame it rolls: a new drawing each frame had its cells
    // made again each frame, and a play cost the shell 4 to 7% of a core
    // (the GPU rig, 2026-11-14).
    readonly property string yarnLooks: MarginCat.companionLooks(yarnAt)
    readonly property var yarnDrawn: MarginCat.companionDrawn(yarnLooks, Theme.pixels)
    readonly property string yarnWasLooks: MarginCat.companionLooks(yarnWas)
    readonly property var yarnWasDrawn: MarginCat.companionDrawn(yarnWasLooks, Theme.pixels)
    // A square of the yarn's thread, in runs of its shade, made once.
    readonly property var threadShades: Pixels.toned(Theme.pixels.yarnThread ?? [])
    readonly property string puppyLooks: MarginCat.companionLooks(puppyAt)
    readonly property var puppyDrawn: MarginCat.companionDrawn(puppyLooks, Theme.pixels)

    // Where `at` logical pixels falls on one of the screen's own.
    function snapped(at: real): real {
        return Math.round(at * ratio) / ratio;
    }
}
