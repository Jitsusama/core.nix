// The ledge's own view, MarginCatLedge.qml, driven as her screen drives
// it: what she's doing, her seat and her window's tile handed to it, and
// what it then plans and draws read back. Five changes of 16 December
// rest on this wiring (the row riding its workspace, his way in from off
// the screen, his paw on the letters, his following her by the air, and
// his run after her in sight along level tops), and
// every other case holds the rule those plan with, never the view that
// asks it: were the wiring wrong, none of them would show on his screen
// (Joel, 2026-12-15: "follow after the kitty when I move windows";
// 2026-12-16: "same with the dog & mail &etc"). It runs on the clock, so
// it holds what was planned and how things stand at each rest, and of
// the frames between only what lasts a second or more; no count of
// frames, which a busy builder stretches. Her screen's own side of the
// wiring (MarginCatScreen.qml) needs niri, and is the desktop's tests'.
// the-ledge-plays-what-her-screen-hands-it runs this through Quickshell
// itself, over the account's own theme and the margin's own word. It
// exits 0 once every case holds, and otherwise 1, saying which didn't.
// Long because its cases play in turn in the one shell, each from where
// the last left her and the puppy, as her day does.
import Quickshell
import QtQuick
import qs
import qs.surfaces

ShellRoot {
    id: root

    // The screen, in logical pixels.
    readonly property int across: 760

    // Her window across the screen, its top's ends 20 short of the
    // screen's edges, and a lone one in the screen's middle.
    readonly property var wide: ({ left: 20, top: 400, width: 720 })
    readonly property var lone: ({ left: 200, top: 400, width: 360 })
    // Two side by side, a gap of 32 between their tops.
    readonly property var west: ({ left: 20, top: 400, width: 344 })
    readonly property var east: ({ left: 396, top: 400, width: 344 })
    property var column: wide
    // The tile of the window her seat is counted from, as niri's layout
    // says it, once a case scrolls the strip (scrolls()).
    property var tile: null
    // Her window is moved under her as she's strolled off her seat at play, the
    // row laid at that seat: it goes as far as she goes, from where it lay. Borne
    // to her place it leapt its lead of her in the ride's first turn, past her
    // window's edge, where it was cut (a real niri, 2026-12-18: 120 px).
    function strolled(): void {
        const slid = { left: 356, top: 400, width: 344 };
        const lay = [ledge.lie, ledge.bagAt, ledge.puppyAt];
        const plays = (x, more) => does(Object.assign({ place: { x, y: 336 }, sitting: false,
            walking: false, tiles: [slid] }, more));
        const before = cuts;
        seen = [];
        blank = 0;
        doing = does({ place: { x: 566, y: 336 }, sitting: false, walking: false,
            tiles: [west, east] });
        after(300, () => {
            // Moved a column over, which is no scroll of the strip (Waits.scrolled).
            column = slid;
            home = { x: 586, y: 336 };
            tile = { id: 1, column: 1, row: 1, left: 356, top: 400, width: 344, height: 200 };
            doing = plays(566, { borne: true });
            after(40, () => {
                const first = ledge.drawnAt.x;
                doing = plays(546, { borne: true });
                after(40, () => {
                    const next = ledge.drawnAt.x;
                    doing = plays(526, {});
                    after(600, () => {
                        expect("her ride begun strolled off her seat: the row is where it lay "
                            + "in its first turn, goes as far as she goes and is set down at "
                            + "her seat there, all as it lay, nothing packed and never cut",
                            [first, next, ledge.drawnAt, [ledge.lie, ledge.bagAt, ledge.puppyAt],
                                blank, cuts - before, ledge.drawnOn, seen.some(on =>
                                    /^(packs|sweeps|loads|falls|lands|follows|goes)$/
                                        .test(on.beat))],
                            [626, 606, { x: 586, y: 336 }, lay, 0, 0, slid, false]);
                        doing = does({ tiles: [slid] });
                        MarginSays.letters = 0;
                        until("gone from her window where it rests",
                            () => ledge.showing === null && !ledge.up, downs);
                    });
                });
            });
        });
    }

    // A tall window in the east column, its top level with the loft.
    readonly property var tall: ({ left: 396, top: 200, width: 344 })

    // From a top in the next column down to a stack's lower row he goes round
    // by the screen's edge, out along the top over her column, so he waits on
    // ground past her top's far end: drawn there, not cut away at her top's
    // end (a real niri, 2026-12-18: gone for five seconds as he waited, and
    // back as he crossed onto the top over hers). And in no case was he cut.
    function downs(): void {
        const tiles = [loft, west, tall];
        const bound = { x: 280, y: 336, left: 9000, column: west, tops: null, tiles };
        column = tall;
        home = { x: 660, y: 136 };
        doing = does({ tiles });
        MarginSays.letters = 2;
        until("laid out on the tall window", () => rests(2), () => {
            seen = [];
            blank = 0;
            const before = cuts;
            doing = does({ sitting: false, departing: true, place: { x: 380, y: 250 }, bound });
            until("his wait to go round down planned", () => ledge.lifted === 100
                && ledge.showing === null && ledge.stands.puppy.waits === true, () => {
                doing = does({ sitting: false, departing: true, place: { x: 300, y: 336 },
                    bound });
                until("his way round down planned", () => ledge.showing !== null, () => {
                    column = west;
                    home = { x: 280, y: 336 };
                    doing = does({ tiles });
                    until("laid out beside her on the lower row", () => rests(2), () => {
                        expect("down to the next column's lower row he waits past her top's "
                            + "far end and goes round by the edge: drawn all the way, on his "
                            + "own top or hers, never cut away, and in no case before",
                            [blank, cuts - before, before, seen.every(on => Math.abs(on.up) < 12
                                || Math.abs(on.up - 100) < 12), seen.some(on => on.up === 100
                                && on.pose === "puppyPostingSat"), flew(), ledge.lie.length],
                            [0, 0, 0, true, true, false, 2]);
                        ends();
                    });
                });
            });
        });
    }
    property var home: ({ x: 300, y: 336 })
    property var doing: does({})
    // Where the puppy was drawn, each time it changed, and what failed.
    property var seen: []
    property int blank: 0
    // How many times over half of it, on the glass, lay outside the stretch the
    // row draws it within, where it's cut away (MarginCatRow.qml). Half and two
    // of its pixels is its rump past the end of a top too short for the row.
    property int cuts: 0
    // How many drawings he crouched or nosed in, and how many times his head was
    // drawn before the lying bag in another drawing, or not in one of those.
    property int bowed: 0
    property int unbowed: 0
    // How many runs after her were planned, since last set to none.
    property int runs: 0
    // How many strides he was drawn in with his bag on and a letter in his
    // jaws, and in how many of those the letter wasn't two of his pixels on
    // from his jaws' place, clear of his bag (MarginCatHolds.js).
    property int laden: 0
    property int unclear: 0
    property var failures: []
    // What's waited for next, and what's done once it's so.
    property var waits: null

    function does(more: var): var {
        // Not sat she's on a walk to a seat, as her screen says it, unless said at play.
        return Object.assign({ place: root.home, sitting: true, departing: false, moving: false,
            held: false, landed: false, riding: false, borne: false, sliding: false,
            back: false, heard: true, walking: more.sitting === false }, more);
    }

    function expect(name: string, got: var, want: var): void {
        if (JSON.stringify(got) !== JSON.stringify(want))
            failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
    }

    // A showing's gestures in turn, each named once as it begins.
    function beats(showing: var): string {
        return showing.steps.map(step => step.beat)
            .filter((beat, at, all) => at === 0 || beat !== all[at - 1]).join(" ");
    }

    // Where a step of a showing takes him, frame by frame: nowhere, where
    // it's a step he stands through, or there's no such step.
    function went(step: var): var {
        return step?.way ?? [];
    }

    function until(name: string, so: var, then: var): void {
        waits = { name, so, then };
        checks();
    }

    function checks(): void {
        if (waits === null || !waits.so())
            return;
        const { then } = waits;
        waits = null;
        then();
    }

    function after(ms: int, then: var): void {
        pause.then = then;
        pause.interval = ms;
        pause.restart();
    }

    function ends(): void {
        for (const failure of failures)
            console.warn(`FAIL ${failure}`);
        Qt.callLater(() => Qt.exit(root.failures.length === 0 ? 0 : 1));
    }

    // What the row draws (MarginCatRow.qml), undermost first, each with its
    // place in the order.
    function layers(): var {
        const drawn = [];
        for (let nth = 0; nth < ledge.children.length; nth++) {
            const row = ledge.children[nth];
            for (let at = 0; row.objectName === "row" && at < row.children.length; at++)
                drawn.push(`${row.children[at].objectName} ${row.children[at].z}`);
        }
        return drawn;
    }

    // How many of his columns the row draws before the lying bag: his head's as
    // he bows at its lip, and none otherwise.
    function headed(): int {
        for (let nth = 0; nth < ledge.children.length; nth++) {
            const row = ledge.children[nth];
            if (row.objectName === "row")
                return row.children[3].children[0].head;
        }
        return -1;
    }

    // At rest: nothing showing, the pile laid and the puppy sat by it.
    function rests(letters: int): bool {
        return ledge.showing === null && ledge.lie.length === letters && ledge.about
            && ledge.lifted === 0;
    }

    FloatingWindow {
        visible: true
        implicitWidth: root.across
        implicitHeight: 600
        color: "black"

        MarginCatLedge {
            id: ledge

            anchors.fill: parent
            pixel: 2
            ratio: 1
            wide: 64
            across: root.across
            home: root.home
            column: root.column
            sat: root.tile
            doing: root.doing
            carded: false
            visited: false
            unwatched: false
            // Twice his trip to his bag, so the wait shows on any builder
            // that isn't stalled, and the case is done in good time.
            fetchEvery: 6000
            onStandsChanged: {
                const lies = ledge.lies;
                const left = lies === null ? 0 : lies.side > 0
                    ? lies.middle + ledge.puppyAt * lies.pixel
                    : lies.middle - (ledge.puppyAt + 32) * lies.pixel;
                const middle = left + ledge.wide / 2;
                const slack = 2 * ledge.pixel;
                if (ledge.pose !== "" && lies !== null && middle > 0 && middle < root.across
                    && (middle < ledge.reach.from - slack || middle > ledge.reach.to + slack))
                    root.cuts += 1;
                const bows = /Crouching|Nosing/.test(ledge.pose);
                root.bowed += bows ? 1 : 0;
                root.unbowed += bows === (root.headed() === 20) ? 0 : 1;
                const jaws = ledge.stands.held;
                const bears = jaws !== null && /^puppyBearing[A-D](On)?$/.test(ledge.pose);
                root.laden += bears ? 1 : 0;
                root.unclear += bears && ledge.held.x !== jaws.x + 2 * ledge.faces ? 1 : 0;
                if (ledge.pose !== "")
                    root.seen.push({ beat: ledge.beat, past: ledge.past, from: ledge.reach.from,
                        to: ledge.reach.to, x: ledge.puppyAt, up: ledge.lifted, pose: ledge.pose });
                else
                    root.blank += 1;
                root.checks();
            }
            onShowingChanged: {
                if ((ledge.showing?.steps ?? []).some(step => step.beat === "follows" && step.way))
                    root.runs += 1;
                root.checks();
            }
        }
    }

    Timer {
        id: pause

        property var then: null

        onTriggered: then()
    }

    // A case that never comes to what it waits for says which, and ends.
    Timer {
        interval: 375000
        running: true
        onTriggered: {
            // With how the ledge stood then, so a stall can be told from a wrong plan.
            const stood = [ledge.pose, ledge.beat, ledge.lie.length, MarginSays.letters,
                ledge.showing === null ? "at rest" : root.beats(ledge.showing)];
            root.failures.push(`never came: ${root.waits?.name ?? "the end"}, at ${stood}`);
            root.ends();
        }
    }

    Component.onCompleted: {
        MarginSays.letters = 2;
        until("his coming planned", () => ledge.showing !== null, comes);
    }

    // New mail, her top ending near the screen's edge: he bounds in over
    // the gap, drawn past her top's end to the screen's edge, and only then.
    function comes(): void {
        const way = ledge.showing.steps[0];
        expect("with new mail the view plans his way in from off the screen, past her top's end",
            [way.beat, way.past, went(way).some(on => on.y > 0)], ["comes", 1, true]);
        // Any drawing past his way in will do, so a builder that stalls
        // through one gesture still finds him about the next.
        until("landed and about his round",
            () => ledge.showing !== null && seen.some(on => on.beat !== "comes"), slides);
    }

    // The ground slides under the row and comes back (a swipe let go
    // where it began): it's held in the drawing it was on, and goes on.
    function slides(): void {
        const held = () => JSON.stringify([ledge.pose, ledge.puppyAt, ledge.lie, ledge.played()]);
        doing = does({ sliding: true });
        const was = held();
        const drew = seen.length;
        after(400, () => {
            expect("the ground sliding under it, the row is held in the drawing it was on",
                [held() === was, seen.length, ledge.showing !== null], [true, drew, true]);
            doing = does({});
            until("laid and sat", () => rests(2), heeds);
        });
    }

    // She hops where she sits and lands: his head goes up at her and
    // down again, the pile as it lay (Rests.heeds).
    function heeds(): void {
        const turned = () => ledge.stands.puppy?.minds ?? "";
        expect("the lying bag is drawn over the puppy, and the puppy over the pile, so the bag "
            + "is seen whole where he stands over it; his head as he crouches and noses the "
            + "letters in, and the letter in his jaws, are drawn before the bag",
            [layers(), unbowed, bowed > 0], [["pile 0", "puppy 0", "bag 0", "before 0"], 0, true]);
        doing = does({ place: { x: home.x, y: home.y - 60 } });
        until("his head up at her", () => ledge.showing === null && turned() === "up", () => {
            expect("she hops where she sits: sat at ease, his head goes up at her",
                [ledge.pose, ledge.lie.length, ledge.beat], ["puppyLookingUp", 2, ""]);
            doing = does({});
            until("his head down again", () => rests(2) && turned() === "", () => {
                expect("she lands: his head comes down to the pile again",
                    [ledge.pose, ledge.lie.length], ["puppyOffering", 2]);
                blinks();
            });
        });
    }

    // What's on the glass of the row: whether it's drawn at all, how many
    // letters lie, whether he's about, and how often he has been nowhere.
    function shown(): var {
        return [ledge.lies !== null, ledge.lie.length, ledge.about, blank];
    }

    // Her screen says no seat for her for a report, she sat where she
    // sat, as the keys go to another window (a real niri, 2026-12-17):
    // nothing leaves the glass for it, and nothing is brought anew (Joel,
    // 2026-12-16 19:24Z: "he jumps up and down from the top"). An idle of
    // his own may begin meanwhile, so no drawing is held, only that he
    // and the pile are there throughout and he never comes again.
    function blinks(): void {
        const [sat, was, drew] = [home, shown(), seen.length];
        doing = does({});
        home = null;
        column = null;
        after(20, () => {
            expect("her seat unsaid for a moment: the pile and the puppy stay on the glass",
                shown(), was);
            home = sat;
            column = wide;
            after(300, () => {
                expect("her seat said again: nothing went meanwhile and he came by no way in",
                    [shown(), seen.slice(drew).some(on => on.beat === "comes")], [was, false]);
                until("at rest by his pile again", () => rests(2), () => rides(40, ridesBack));
            });
        });
    }

    // Her window rides `by` across the screen with her sat on it, as niri
    // scrolls the strip: her seat's tile is said moved first, her ride a
    // report later, her place set to her seat at once (her screen's
    // rideTo). The row goes with her whole, laid at her new seat in that
    // turn, nothing packed and nothing brought anew (Joel, 2026-12-16
    // 06:19Z: "staying fixed on the window it is perched on, same with
    // the dog & mail &etc"); her screen draws it her lag short of there.
    function rides(by: int, then: var): void {
        const [was, drew] = [shown(), seen.length];
        const anew = () => seen.slice(drew).some(on =>
            ["comes", "packs", "loads", "unloads", "goes", "follows"].includes(on.beat));
        column = { left: column.left + by, top: column.top, width: column.width };
        home = { x: home.x + by, y: home.y };
        after(20, () => {
            expect(`her seat moved ${by} under her, her ride not yet said: the row stays as it lay`,
                [shown(), ledge.drawnAt?.x], [was, home.x - by]);
            doing = does({ riding: true });
            after(60, () => {
                expect(`her window rides ${by} with her sat on it: the row is laid at her new seat`,
                    [shown(), ledge.drawnAt?.x, ledge.lies?.middle, anew()],
                    [was, home.x, home.x + 32, false]);
                doing = does({});
                after(300, () => {
                    expect(`her ride of ${by} done: nothing went and nothing was brought anew`,
                        [shown(), ledge.drawnAt?.x, anew()], [was, home.x, false]);
                    until("at rest after her ride", () => rests(2), then);
                });
            });
        });
    }

    // And back, so the cases after find her where they left her.
    function ridesBack(): void {
        rides(-40, ridesOff);
    }

    // Her window rides part off the glass with her sat on it: her seat on
    // it is the middle of what's seen by then, 12 over and not the 100
    // she rode (a real niri, 2026-12-17: the row went bare for it). The
    // row goes where she does, and back with her as the strip scrolls back
    // before that ride is done.
    function ridesOff(): void {
        const [was, drew, sat, under] = [shown(), seen.length, home, column];
        const anew = () => seen.slice(drew).some(on =>
            ["comes", "packs", "loads", "unloads", "goes", "follows"].includes(on.beat));
        column = { left: under.left - 100, top: under.top, width: under.width };
        home = { x: sat.x - 12, y: sat.y };
        doing = does({ riding: true, place: { x: sat.x - 100, y: sat.y } });
        after(60, () => {
            expect("her window rides part off the glass: the row goes where she rides to",
                [shown(), ledge.drawnAt?.x, ledge.lies?.middle, anew()],
                [was, sat.x - 100, sat.x - 68, false]);
            column = under;
            home = sat;
            doing = does({ riding: true });
            after(60, () => {
                expect("and back before that ride is done: the row is beside her seat again",
                    [shown(), ledge.drawnAt?.x, anew()], [was, sat.x, false]);
                doing = does({});
                until("at rest after her ride off the glass", () => rests(2), leaves);
            });
        });
    }

    function leaves(): void {
        const way = seen.filter(on => on.beat === "comes");
        const rest = seen.filter(on => on.beat !== "comes");
        // The pile lies on her left here, so his way in is by the screen's
        // left edge, 20 pixels past her top's end.
        expect("he's drawn past her top's end only on his way in, to the screen's edge, "
            + "or off her ground",
            [ledge.side, way.length > 0, way.every(on => on.past === 1 && on.from === 0
                && on.to >= 740), rest.every(on => on.up !== 0
                || (on.past === 0 && on.from === 20 && on.to === 740)), ledge.within],
            [-1, true, true, true, { from: 20, to: 740 }]);
        // Her seat is said on a top above, as niri lays her window out anew, for longer
        // than any blink: she sits by the row yet, and it packed at that word.
        const [sat, lay] = [home, [ledge.lie, ledge.bagAt]];
        seen = [];
        home = { x: sat.x, y: sat.y - 200 };
        doing = does({ place: sat });
        after(600, () => {
            expect("her seat said on another top and she not yet off for it: nothing is "
                + "packed, the row as it lay beside her",
                [[ledge.lie, ledge.bagAt], ledge.up, seen.some(on =>
                    /^(packs|sweeps|loads|follows|goes)$/.test(on.beat))], [lay, true, false]);
            // And at play a little way along her top as it's said: he waits her play out.
            doing = does({ place: { x: sat.x + 60, y: sat.y }, sitting: false, walking: false });
            after(600, () => {
                expect("nor while she's at play, her seat said there yet: he packs as she "
                    + "sets off for it and no sooner",
                    [[ledge.lie, ledge.bagAt], ledge.up, seen.some(on =>
                        /^(packs|sweeps|loads|follows|goes)$/.test(on.beat))], [lay, true, false]);
                home = sat;
                doing = does({});
                // She sets off for another window.
                after(40, () => {
                    doing = does({ sitting: false, departing: true });
                    until("his packing planned", () => ledge.showing !== null
                        && beats(ledge.showing).indexOf("packs") >= 0, packs);
                });
            });
        });
    }

    function packs(): void {
        const last = ledge.showing.steps[ledge.showing.steps.length - 1];
        expect("she sets off for another window: the view has him pack and spring at once",
            [beats(ledge.showing), went(last).some(on => on.y > 0), ledge.showing.done.puppy],
            ["packs sweeps loads goes", true, null]);
        until("gone", () => !ledge.up && ledge.showing === null, () => {
            after(400, () => {
                expect("he's gone while she walks yet, and nothing is drawn until she sits",
                    [root.doing.departing, ledge.up, ledge.pose, ledge.lie.length,
                        ledge.showing === null],
                    [true, false, "", 0, true]);
                sits();
            });
        });
    }

    // She sits on the lone window: only then does he come, from over the
    // screen's top to his bag's place, never by an end of her top.
    function sits(): void {
        column = lone;
        home = { x: 348, y: 336 };
        doing = does({});
        until("his landing planned", () => ledge.showing !== null, () => {
            const [falls, lands] = ledge.showing.steps;
            const fall = went(falls);
            const land = went(lands);
            expect("her sitting starts his drop beside her, from over the screen's top",
                [beats(ledge.showing).split(" ").slice(0, 3), falls?.past ?? null,
                    fall[0]?.y ?? null, fall.every(on => on.x === land[0]?.x), land[0]?.y ?? null],
                [["comes", "hails", "unloads"], 0, 200, true, 0]);
            seen = [];
            until("laid out again", () => rests(2), returns);
        });
    }

    // Her workspace moves from under the row: held as it slides, gone in
    // the turn the slide ends, and counted, so he comes after her again.
    // Moved to another workspace and back before the slide was done: the
    // row rides home with the workspace she left and goes on as it lay,
    // though her screen says the slide over a call before it says she's
    // no longer moving (MarginCatScreen.qml's rodeHome(), then arrive()).
    function returns(): void {
        expect("the pile lies on her new window, and he was drawn within its top all the way",
            [ledge.within, seen.every(on => on.up !== 0
                || (on.past === 0 && on.from === 200 && on.to === 560))],
            [{ from: 200, to: 560 }, true]);
        doing = does({ departing: true, moving: true, sliding: true });
        const drew = seen.length;
        after(200, () => {
            doing = does({ departing: true, moving: true, back: true });
            doing = does({ back: true });
            after(400, () => {
                expect("moved away and back mid-slide, the view keeps the row that rode home",
                    [seen.length, ledge.lie.length, ledge.about, ledge.showing === null],
                    [drew, 2, true, true]);
                moves();
            });
        });
    }

    function moves(): void {
        const drew = seen.length;
        const seat = { x: 474, y: 336 };
        // Her last stretch to her seat on the next workspace, in from its right.
        const walks = x => does({ sitting: false, departing: true, moving: true,
            place: { x, y: 336 },
            bound: { x: 474, y: 336, left: 1500, column: east, tops: null, tiles: [east] } });
        doing = does({ sitting: false, departing: true, moving: true, sliding: true });
        after(400, () => {
            expect("her workspace sliding off, the row is held as it lay",
                [seen.length, ledge.lie.length, ledge.showing === null], [drew, 2, true]);
            doing = does({ sitting: false, departing: true });
            expect("the slide done, it's gone in that turn and he keeps count of it",
                [ledge.up, ledge.stands.seen], [false, 2]);
            column = east;
            home = seat;
            seen = [];
            doing = walks(660);
            until("his coming behind her planned", () => ledge.showing !== null, () => {
                const way = ledge.showing.steps.find(step => step.way);
                expect("on her next workspace he's in behind her on her last stretch, over "
                    + "the end she came by",
                    [ledge.drawnAt, ledge.side, beats(ledge.showing), way.past,
                        went(way).some(on => on.y > 0)],
                    [seat, 1, "trails follows hails", 1, true]);
                doing = walks(500);
                until("in behind her", () => ledge.about, () => {
                    doing = does({});
                    until("laid out on her next workspace", () => rests(2), () => {
                        expect("he came along her top, never from over the screen's",
                            [seen[0].past, seen.every(on => on.up < 50)], [1, true]);
                        sets();
                    });
                });
            });
        });
    }

    // She sets off for the window beside hers, her way all along level
    // tops and over the gap between (Joel, 2026-12-16: "the puppy, when
    // moving across windows, needs to jump like the kitty instead of
    // disappearing and reappearing"): he packs and stands; then the ledge
    // is drawn at her seat to be and he runs after her in sight.
    readonly property var bound: ({ x: 98, y: 336, left: 2500, column: west,
        tops: [east, west] })
    function sets(): void {
        doing = does({ sitting: false, departing: true, bound });
        until("his packing for the run planned", () => ledge.showing !== null, () => {
            expect("she sets off along level tops: the view has him pack and stand, never spring",
                [beats(ledge.showing), ledge.showing.done.puppy?.set ?? null, ledge.drawnAt],
                ["packs sweeps loads", "laden", { x: 474, y: 336 }]);
            until("his run planned", () => (ledge.showing?.steps ?? [])
                .some(step => step.beat === "follows" && step.way),
                () => scrolls(-30, () => scrolls(30, chases)));
        });
    }

    // niri scrolls the strip `by` as he runs after her, the keys gone on
    // to a column off the glass (Joel, 2026-12-16 19:24Z: "he jumps up and
    // down from the top"): the window she sat on last is said that far
    // across, and her way anew a report later. All the ledge keeps goes
    // over with the tops in that turn, drawn a lag short of there, and his
    // run stands as planned: not cut, nothing packed and nothing brought
    // anew. And back before that scroll is done, the two adding up, from
    // her first, so he's let no nearer her for the cases after. The window
    // she left is off the glass from here on, her seat on it nowhere.
    function scrolls(by: int, then: var): void {
        const [run, drew, at] = [ledge.showing, seen.length, ledge.drawnAt.x];
        const over = one => Object.assign({}, one, { left: one.left + by });
        const anew = () => seen.slice(drew).some(on =>
            ["comes", "packs", "loads", "unloads", "goes", "hails"].includes(on.beat));
        const way = Object.assign({}, doing.bound, { x: doing.bound.x + by,
            column: over(doing.bound.column), tops: doing.bound.tops.map(over) });
        tile = tile ?? { id: 2, column: 2, row: 1, left: 396, top: 400, width: 344, height: 200 };
        home = null;
        tile = over(tile);
        after(20, () => {
            expect(`the strip scrolls ${by} under his run, her way not yet said anew: it stands`,
                [ledge.showing === run, ledge.drawnAt.x, ledge.aside * by < 0,
                    Math.abs(ledge.aside) <= Math.abs(by) + 30],
                [true, at + by, true, true]);
            doing = Object.assign({}, doing, { bound: way });
            after(60, () => {
                expect(`her way said anew ${by} across: his run stands as planned, nothing anew`,
                    [ledge.showing === run, ledge.drawnAt.x, ledge.beat, anew()],
                    [true, at + by, "follows", false]);
                then();
            });
        });
    }

    // She tarries where she set off from, whatever her plan said: he's
    // held behind her. Then she sits, and he comes on over the gap.
    function chases(): void {
        const way = ledge.showing.steps.find(step => step.way);
        expect("packed, the ledge is drawn at her seat to be and he's to run to her over the gap",
            [ledge.drawnAt, ledge.side, way.past, went(way)[0].x <= 236, went(way)[0].x > 226,
                went(way).some(on => on.y > 0), went(way)[went(way).length - 1].x],
            [{ x: 98, y: 336 }, 1, 1, true, true, true, 44]);
        seen = [];
        blank = 0;
        after(1500, () => {
            // Her middle is 188 of his pixels out from her seat to be.
            expect("she tarries: he's held where he'd come nearer her than his bag's place",
                [ledge.puppyAt >= 188 + 44, ledge.showing !== null, ledge.beat],
                [true, true, "follows"]);
            column = west;
            home = { x: 98, y: 336 };
            tile = { id: 1, column: 1, row: 1, left: 20, top: 400, width: 344, height: 200 };
            doing = does({});
            until("in the air over the gap", () => ledge.lifted > 0, () => leaps(40, lands));
        });
    }

    // The strip scrolls `by` as he's in the air over the gap, she sat on
    // her new top and riding with it: both tops go over by the one vector
    // and his arc stands, counted from the ledge, so he lands where he
    // would have, on her top.
    function leaps(by: int, then: var): void {
        const [run, drew] = [ledge.showing, seen.length];
        const anew = () => seen.slice(drew).some(on =>
            ["comes", "packs", "loads", "goes", "hails"].includes(on.beat));
        runs = 0;
        tile = Object.assign({}, tile, { left: tile.left + by });
        column = { left: west.left + by, top: west.top, width: west.width };
        home = { x: home.x + by, y: home.y };
        after(20, () => {
            doing = does({ riding: true });
            after(60, () => {
                expect(`the strip scrolls ${by} as he's in the air over the gap: his arc stands`,
                    [ledge.showing === run, ledge.drawnAt.x, ledge.heard.bound?.x ?? null,
                        ledge.drawnOn?.left ?? null, anew()],
                    [true, 98 + by, 98 + by, 20 + by, false]);
                doing = does({});
                until("laid out beside her, scrolled",
                    () => rests(2) && ledge.within.to === 364 + by, () => then(by));
            });
        });
    }

    // He lands on her top where he would have; and the strip scrolls back
    // with the row laid, she carrying it, for the cases after.
    function lands(by: int): void {
        const air = seen.filter(on => on.up > 0);
        expect("she sits, he comes on: in the air only over the gap, in sight all the way",
            [air.length > 0, air.every(on => on.x > 117 - 32 - 4 && on.x < 133), blank,
                seen.every(on => on.past === 1 ? on.to === 760 : on.to - on.from === 344
                    && (on.from === 20 || on.from === 20 + by))],
            [true, true, 0, true]);
        expect("the pile lies beside her on the window she went to, no run planned anew",
            [ledge.within, ledge.side, ledge.lie.length, ledge.stands.seen, runs],
            [{ from: 20 + by, to: 364 + by }, 1, 2, 0, 0]);
        tile = Object.assign({}, tile, { left: 20 });
        column = west;
        home = { x: 98, y: 336 };
        doing = does({ riding: true });
        after(60, () => {
            doing = does({});
            until("laid out beside her", () => rests(2) && ledge.within.to === 364, strays);
        });
    }

    // She sets off back for the east window, to a seat with room on his
    // side of it, he's to run after her, and she changes her mind for a
    // way he can't run: his run is cut short where he is, through a
    // drawn halt, and he goes after her from there.
    function strays(): void {
        const back = { x: 600, y: 336, left: 2500, column: east, tops: [west, east] };
        const runs = () => (ledge.showing?.steps ?? [])
            .some(step => step.beat === "follows" && step.way);
        doing = does({ sitting: false, departing: true, bound: back });
        until("his run back planned", runs, () => {
            const from = ledge.puppyAt;
            doing = does({ sitting: false, departing: true });
            until("his run cut short", () => ledge.showing !== null && !runs(), () => {
                expect("her mind changes as he runs: he halts where he is, never run on",
                    [beats(ledge.showing), ledge.puppyAt > 44, from - ledge.puppyAt < 8,
                        ledge.showing.done.puppy.set, ledge.past],
                    ["hails", true, true, "laden", 1]);
                until("his going after her planned", () => ledge.showing !== null
                    && beats(ledge.showing) !== "hails", () => {
                    expect("halted, he goes after her from where he stands",
                        [beats(ledge.showing), ledge.drawnAt], ["goes", { x: 600, y: 336 }]);
                    column = east;
                    home = { x: 600, y: 336 };
                    doing = does({});
                    until("laid out on the east window",
                        () => rests(2) && ledge.within.from === 396, climbs);
                });
            });
        });
    }

    // A window over the west one, its top 200 higher: her way there
    // climbs, so she tells no tops, only every tile on the glass. He
    // packs and waits in sight on his own top, counted from her seat to
    // be and as far under it; and once she's whole on her new top he
    // goes after her from top to top, never off the screen.
    readonly property var loft: ({ left: 20, top: 200, width: 344 })
    readonly property var climb: ({ x: 98, y: 136, left: 6000, column: loft, tops: null,
        tiles: [loft, west, east] })
    function climbs(): void {
        const follows = () => (ledge.showing?.steps ?? []).some(step => step.beat === "follows");
        seen = [];
        blank = 0;
        // She's over the corner of his top by the time he has packed,
        // a square clear of it up the window's side.
        const beside = { x: east.left - 128, y: 250 };
        doing = does({ sitting: false, departing: true, place: beside, bound: climb });
        until("his wait planned", () => follows() && ledge.lifted !== 0, () => {
            const last = ledge.showing.steps[ledge.showing.steps.length - 1];
            const ways = ledge.showing.steps.filter(step => step.way);
            expect("her way climbs: packed, he sits where his way leaves his own top, gone "
                + "on to its very end in one, the ledge at her seat to be",
                [ledge.drawnAt, ledge.side, ledge.lifted, last.stands.puppy.pose, last.rest,
                    ways.length, last.stands.puppy.x],
                [{ x: 98, y: 136 }, 1, -100, "puppyPostingSat", true, 1,
                    (east.left - 130) / 2]);
            rises();
        });
    }

    // She rises over his top on her way: his head goes after her, and
    // as she's whole on her new top he wags once and hops to it.
    function rises(): void {
        doing = does({ sitting: false, departing: true, place: { x: east.left - 128, y: 280 },
            bound: climb });
        until("his look up at her", () => ledge.pose === "puppyPostingSatLooking", () => {
            expect("she rises over his top as he waits: he looks up at her, sat where he is",
                [ledge.lifted, ledge.stands.puppy.waits], [-100, true]);
            doing = does({ sitting: false, departing: true, place: { x: 280, y: 136 },
                bound: climb });
            until("his hop planned", () => (ledge.showing?.steps ?? [])
                .some(step => went(step).some(on => on.y < 0 && on.y > -100)), () => {
                const ways = ledge.showing.steps.filter(step => step.way);
                const last = went(ways[ways.length - 1]);
                expect("she's whole on her new top: he wags once, is up and after her by a "
                    + "hop to it",
                    [ledge.showing.steps[0].stands.puppy.pose, went(ways[0])[0].y,
                        last[last.length - 1].x, last[last.length - 1].y],
                    ["puppyPostingSatWag", -100, 44, 0]);
                column = loft;
                home = { x: 98, y: 136 };
                doing = does({});
                until("laid out beside her on the loft",
                    () => rests(2) && ledge.within.to === 364, () => {
                        expect("he was drawn all the way, from under her top up onto it",
                            [blank, seen.some(on => on.up === -100),
                                seen.some(on => on.up < 0 && on.up > -100),
                                seen[seen.length - 1].up, ledge.lie.length, ledge.stands.seen],
                            [0, true, true, 0, 2, 0]);
                        backs();
                    });
            });
        });
    }

    // She sets off down for the east window and turns back, as he waits
    // on the loft, to another seat on that very top: the ledge is drawn
    // there and he runs to her along it, never in the air, never gone.
    function backs(): void {
        const tiles = [loft, west, east];
        // She's over the loft's corner, a square clear of it down its side.
        doing = does({ sitting: false, departing: true, place: { x: 428, y: 250 },
            bound: { x: 600, y: 336, left: 4000, column: east, tops: null, tiles } });
        until("his wait at the loft's end planned", () => ledge.lifted === 100
            && ledge.showing === null && ledge.stands.puppy.waits === true, () => {
            seen = [];
            blank = 0;
            doing = does({ sitting: false, departing: true,
                bound: { x: 60, y: 136, left: 2000, column: loft, tops: null, tiles } });
            until("his run back along the loft planned", () => ledge.lifted === 0
                && (ledge.showing?.steps ?? []).some(step => step.beat === "follows"), () => {
                const ways = ledge.showing.steps.filter(step => step.way);
                expect("she turns back to a seat on the top he waits on: the ledge is "
                    + "drawn there and he runs to her along it",
                    [ledge.drawnAt, ledge.backed, ways.length > 0,
                        ways.every(step => went(step).every(on => (on.y ?? 0) === 0))],
                    [{ x: 60, y: 136 }, "60,136", true, true]);
                home = { x: 60, y: 136 };
                doing = does({});
                until("laid out beside her again on the loft", () => rests(2), () => {
                    expect("he was drawn all the way back to her, on that one top",
                        [blank, seen.every(on => on.up === 0 || on.up === 100),
                            seen[seen.length - 1].up, ledge.lie.length],
                        [0, true, 0, 2]);
                    rounds(west, 336, () => rounds(loft, 136, quits));
                });
            });
        });
    }

    // She sets off for the other row of the loft's column, a stack by
    // the screen's edge: he waits, and once she's whole on her new top he
    // goes round by that edge, out at his top's level and in at hers,
    // and never hops (Joel, 2026-12-16 19:24Z: "the puppy is not racing
    // across the screen"; it sprang a window's height beside the side, a
    // thing hoisted on a wire: a real niri, 2026-12-17).
    function rounds(to: var, y: real, then: var): void {
        const bound = { x: 250, y, left: 4000, column: to, tops: null, tiles: [loft, west, east] };
        // Past the screen's edge, as he's counted from her seat to be.
        const edge = (250 + 16 - to.left) / 2 + to.left / 2;
        doing = does({ sitting: false, departing: true, place: { x: 428, y: 250 }, bound });
        until("his wait to go round planned", () => Math.abs(ledge.lifted) === 100
            && ledge.showing === null && ledge.stands.puppy.waits === true, () => {
            expect("her way is to the other row of his own column: the ledge is drawn at her "
                + "seat to be, the pile for the edge's side, and he waits to go round",
                [ledge.drawnAt, ledge.side, ledge.leapt.hops.legs[0].leaves > 0],
                [{ x: 250, y }, -1, true]);
            seen = [];
            blank = 0;
            doing = does({ sitting: false, departing: true, place: { x: 300, y }, bound });
            until("his way round planned", () => (ledge.showing?.steps ?? [])
                .some(step => went(step).some(on => on.x >= edge)), () => {
                const hid = ledge.showing.steps.find(step => !step.way
                    && step.stands.puppy?.x >= edge);
                expect("she's whole on her new top: out over the screen's edge, off the "
                    + "glass no less than 0.3 s, and in at her level, by no hop",
                    [Math.round(hid?.ms ?? 0), ledge.showing.steps.every(step => went(step)
                        .every(on => Math.abs(on.y ?? 0) < 12 || Math.abs(on.y) > 88))],
                    [300, true]);
                column = to;
                home = { x: 250, y };
                doing = does({});
                until("laid out beside her on the other row", () => rests(2), () => {
                    expect("he was drawn all the way, never between the rows, and was "
                        + "whole off the glass on his way",
                        [blank, seen.every(on => Math.abs(on.up) < 12 || Math.abs(on.up) > 88),
                            seen.some(on => on.x >= edge), seen[seen.length - 1].up,
                            ledge.lie.length],
                        [0, true, true, 0, 2]);
                    then();
                });
            });
        });
    }

    // She sets off back down for the east window, and changes her mind
    // as he waits on the loft: with no way to her from there he goes by
    // the air from where he stands, never set down on a top he isn't on.
    function quits(): void {
        const back = { x: 600, y: 336, left: 4000, column: east, tops: null,
            tiles: [loft, west, east] };
        doing = does({ sitting: false, departing: true, bound: back });
        until("his wait on the loft planned", () => ledge.lifted === 100
            && (ledge.showing?.steps ?? []).some(step => step.rest), () => {
            doing = does({ sitting: false, departing: true });
            until("his going by the air planned", () => ledge.showing !== null
                && beats(ledge.showing).indexOf("goes") >= 0, () => {
                const way = ledge.showing.steps.find(step => step.way);
                expect("her mind changes as he waits: he springs out from his own top",
                    [went(way)[0].y, way.past, ledge.showing.done.puppy],
                    [100, 1, null]);
                enters();
            });
        });
    }

    // No letter left, and then new mail as she sits on the west window,
    // the pile's end of her top out in the screen (Joel, 2026-12-16
    // 19:24Z: "the puppy is not racing across the screen, he jumps up
    // and down from the top"): he's in over the screen's edge onto the
    // east window's top and along the tops to her.
    function enters(): void {
        MarginSays.letters = 0;
        column = west;
        home = { x: 60, y: 336 };
        doing = does({ tiles: [west, east] });
        until("gone with no letter left", () => ledge.showing === null && !ledge.up
            && ledge.stands.seen === 0, () => {
            seen = [];
            doing = does({ tiles: [west], heard: false });
            MarginSays.letters = 2;
            after(120, () => {
                // At rest her screen hears her own tile alone (2026-11-12),
                // and says the rest once the ledge has asked for them.
                expect("new mail, her top's end out in the screen and the other tops unheard: "
                    + "the view asks her screen for them and plans nothing until they're said",
                    [ledge.showing, ledge.up, ledge.scouts], [null, false, true]);
                doing = does({ tiles: [west, east] });
                entersHeard();
            });
        });
    }

    function entersHeard(): void {
        until("his coming along the tops planned", () => ledge.showing !== null, () => {
            const way = ledge.showing.steps.find(step => step.way);
            expect("the tops heard: the view plans his way in over the screen's edge and "
                + "along the tops",
                [beats(ledge.showing).split(" ")[0], way.past, went(way)[0].x > 300],
                ["follows", 1, true]);
            until("laid out beside her by the tops", () => rests(2), () => {
                expect("he came along the tops, never from over the screen's, and nothing "
                    + "is asked of her screen once he sits",
                    [seen[0].x > 300, seen.every(on => on.up < 50), ledge.scouts],
                    [true, true, false]);
                ridesOut();
            });
        });
    }

    // Her window rides wholly off the glass with her sat on it, two steps
    // of the keys at a tap: the row rides off with her, nothing gone from
    // the glass that the window didn't take, and as she sits again he's
    // in along the tops as a first time, by no drop from above.
    function ridesOut(): void {
        const sat = home;
        column = { left: west.left - 760, top: west.top, width: west.width };
        home = null;
        doing = does({ riding: true, place: { x: sat.x - 760, y: sat.y }, tiles: [east] });
        after(60, () => {
            expect("her window rides wholly off the glass with her sat on it: the row rides "
                + "with it", [ledge.drawnAt?.x ?? null, ledge.lie.length, ledge.about],
                [sat.x - 760, 2, true]);
            doing = does({ place: { x: sat.x - 760, y: sat.y }, tiles: [east] });
            after(400, () => {
                expect("off the glass and her ride done, the row is gone unseen, to come as a "
                    + "first time", [ledge.about, ledge.slidOff], [false, true]);
                seen = [];
                column = west;
                home = sat;
                doing = does({ tiles: [west, east] });
                until("laid out beside her by the tops again", () => rests(2), () => {
                    expect("he came along the tops again, never from over the screen's",
                        [seen[0].x > 300, seen.every(on => on.up < 50)], [true, true]);
                    tapsOut();
                });
            });
        });
    }

    // Two steps of the keys at a tap (Joel, 2026-12-16 19:24Z: "he jumps
    // up and down from the top"): she sets off for the next window and he
    // packs; the second step scrolls the window she left wholly off the
    // glass, her walk is caught and she rides off over it, as a real niri
    // had it on 2026-12-17: sat for a report on the window the keys went
    // to, then held short on the one she walked to, riding, and her ride
    // done 70 ms before she walks in at the glass's edge, which her screen
    // says as no level way. He rides off with the strip, drawn, and as
    // she walks on to the window after he runs after her into sight along
    // the tops from the one he packed on, never gone or dropped.
    function tapsOut(): void {
        const over = one => Object.assign({}, one, { left: one.left - 376 });
        const [sat, rode] = [home, { x: home.x - 376, y: home.y }];
        const walks = (place, way) => does({ sitting: false, departing: true, place,
            tiles: [west, east],
            bound: Object.assign({ y: 336, left: 2500, tiles: [west, east] }, way) });
        tile = { id: 1, column: 1, row: 1, left: west.left, top: 400, width: 344, height: 200 };
        doing = walks(home, { x: 600, column: east, tops: [west, east] });
        until("his packing as she sets off", () => ledge.showing !== null, () => {
            seen = [];
            blank = 0;
            tile = over(tile);
            column = over(west);
            home = null;
            after(20, () => {
                [tile, column, home] = [Object.assign({}, tile, { id: 3, left: 396 }), east,
                    { x: 552, y: 336 }];
                doing = does({ place: sat, tiles: [west, east] });
                [tile, column, home] = [Object.assign({}, tile, { id: 2, left: 20 }), west,
                    { x: 176, y: 336 }];
                doing = does({ riding: true, place: rode, tiles: [west, east] });
                after(230, () => {
                    doing = does({ place: rode, tiles: [west, east] });
                    after(70, () => tapsIn(rode.x, walks({ x: -32, y: 336 },
                        { x: 600, column: east, tops: null })));
                });
            });
        });
    }

    function tapsIn(rode: real, walks: var): void {
        expect("her window rides wholly off the glass as he packs: he rides off with it, "
            + "drawn yet", [ledge.up, ledge.stands.puppy !== null, ledge.drawnAt?.x ?? null],
            [true, true, rode]);
        doing = walks;
        // She has sat there before his bag is on: the row waits where it
        // lay, never drawn by her with no run of his seen (Joel,
        // 2026-12-15: "i hate how he just appears when the kitty picks a
        // spot"), and he sets off from where he packed.
        after(600, () => {
            column = east;
            home = { x: 600, y: 336 };
            doing = does({ tiles: [west, east] });
            until("laid out on the east window, run in from off the glass",
                () => rests(2) && ledge.within.from === 396, () => {
                    expect("sat before his bag was on, he ran after her into sight along the "
                        + "tops, never gone, never dropped and never drawn by her unseen",
                        [blank, seen.some(on => on.beat === "follows"),
                            seen.every(on => !["comes", "goes"].includes(on.beat))],
                        [0, true, true]);
                    fetches();
                });
        });
    }

    // Somebody waits, he holds one out, and letters come in a burst: they
    // slid out of his bag by themselves as he sat (Joel, 2026-12-14: "I
    // want them to be brought in"). He fetches them, what came on his way
    // to his bag under the one sweep, and from his seat no more than once
    // in a while, so a burst is one trip and never a puppy shuttling.
    function fetches(): void {
        const offers = () => ledge.showing === null && ledge.stands.offers === true;
        const trips = () => ledge.showing !== null && beats(ledge.showing).startsWith("unpacks");
        MarginSays.letters = 1;
        MarginSays.waited = true;
        until("holding one out", offers, () => {
            MarginSays.letters = 2;
            until("his trip to his bag planned", trips, () => {
                const first = ledge.fetchedAt;
                expect("one more as he holds one out: the view has him fetch it",
                    beats(ledge.showing), "unpacks sweeps sits offers");
                MarginSays.letters = 3;
                until("sat holding it out again", offers, () => {
                    expect("one more on his way to his bag: both go out under the one sweep",
                        [ledge.lie.length, ledge.fetchedAt === first], [2, true]);
                    MarginSays.letters = 4;
                    until("his next trip planned", trips, () => {
                        expect("one more as he has sat: he fetches it only once a while has "
                            + "passed since his last trip began",
                            [ledge.fetchedAt - first >= ledge.fetchEvery, ledge.lie.length],
                            [true, 2]);
                        until("the last one fetched", () => offers() && ledge.lie.length === 3,
                            leavesAlong);
                    });
                });
            });
        });
    }

    // No letter left, the pile's end of her top out in the screen (Joel,
    // 2026-12-16 19:24Z: "he jumps up and down from the top"): he goes out
    // over the gap to the window beside, along its top and off over the
    // screen's edge, never up to the screen's top.
    function leavesAlong(): void {
        MarginSays.waited = false;
        doing = does({ tiles: doing.tiles, heard: false });
        MarginSays.letters = 0;
        seen = [];
        const asked = Date.now();
        // Her screen never says the tops heard: he goes SCOUTS on (400 ms,
        // Comes.SCOUTS), by those it has.
        until("his going planned", () => ledge.showing !== null
            && beats(ledge.showing).indexOf("goes") >= 0, () => {
            expect("the tops never said heard: his going waits on them no longer than SCOUTS",
                [Date.now() - asked >= 380, ledge.sought], [true, true]);
            const way = ledge.showing.steps.find(step => step.beat === "goes");
            expect("no letter left and the pile's end of her top out in the screen: the view "
                + "plans his way out along the tops, a jump over each gap",
                [ledge.side, way.past, went(way).some(on => on.y > 0),
                    went(way).every(on => on.y < 50)], [-1, 1, true, true]);
            until("gone over the screen's edge", () => ledge.showing === null && !ledge.up, () => {
                expect("he went out along the tops, never up over the screen's",
                    [seen.some(on => on.x > 300), seen.every(on => on.up < 50)], [true, true]);
                bears();
            });
        });
    }

    // Somebody waits as mail comes: he's in with his bag on and that
    // letter in his jaws, and its end met his bag's edge, the two one
    // shape (Joel, 2026-12-17: "Even his bag changes sizes when it is on
    // or off him"). The row draws it clear of his bag.
    function bears(): void {
        laden = 0;
        unclear = 0;
        MarginSays.waited = true;
        MarginSays.letters = 1;
        until("in and holding it out", () => ledge.showing === null
            && ledge.stands.offers === true, () => {
            expect("in with his bag on and a letter in his jaws, the view draws the letter "
                + "two pixels clear of his bag in every stride",
                [laden > 0, unclear], [true, 0]);
            MarginSays.waited = false;
            MarginSays.letters = 0;
            until("gone with it again", () => ledge.showing === null && !ledge.up, sides);
        });
    }

    // New mail as she sits at the middle of a lone window by the screen's
    // left edge, its right end out in the screen: the pile was ever laid
    // on her right, and he dropped in. It's on her left, the side he can
    // run in by, and he's in over the screen's edge.
    function sides(): void {
        const left = { left: 20, top: 400, width: 480 };
        column = left;
        home = { x: 228, y: 336 };
        doing = does({ tiles: [left] });
        seen = [];
        MarginSays.letters = 1;
        until("laid out on her left", () => rests(1), () => {
            expect("a lone window by the screen's left edge: the pile is on her left, and he "
                + "came over that edge, never from over the screen's top",
                [ledge.side, seen[0].beat, seen.every(on => on.up < 50)], [-1, "comes", true]);
            bounds();
        });
    }

    // A window alone on its workspace sits mid-glass on his niri, no top
    // between it and either edge, and he dropped in and sprang out: he's
    // in by one bound from the screen's edge, in the air from his first
    // drawing, and out by one off her top's end.
    function bounds(): void {
        const mid = { left: 160, top: 400, width: 440 };
        MarginSays.letters = 0;
        until("gone from the window by the edge", () => ledge.showing === null && !ledge.up, () => {
            column = mid;
            home = { x: 364, y: 336 };
            doing = does({ tiles: [mid] });
            seen = [];
            MarginSays.letters = 1;
            until("laid out on the lone window", () => rests(1), () => {
                const air = seen.filter(on => on.up > 0);
                expect("a window alone mid-glass: he's in over the screen's edge in one bound, "
                    + "in the air from the first and never from over the screen's top",
                    [seen[0].beat, seen[0].up > 0, seen[0].x > 150, air.length >= 10,
                        seen.every(on => on.up < 50)], ["follows", true, true, true, true]);
                seen = [];
                MarginSays.letters = 0;
                until("gone from the lone window", () => ledge.showing === null && !ledge.up,
                    () => {
                        const out = seen.filter(on => on.beat === "goes");
                        expect("and with no letter left he's out by one bound off her top's "
                            + "end, never up over the screen's top",
                            [out.some(on => on.up > 0 && on.x > 150), seen.every(on => on.up < 50)],
                            [true, true]);
                        chains();
                    });
            });
        });
    }

    // A stack in a middle column, a top either side at its upper row's
    // level and none at its lower, so no edge serves both rows: he sprang
    // a window's height up the side. As she climbs he drops off his row's
    // end to the floor and gallops to his run-up short of the screen's
    // edge, where he waits sat; once she's whole on her top he's out over
    // the edge, in at her level and over the gap to her (E6N55C,
    // 2026-12-18: "he never springs up a window's height; up is always by
    // going round").
    readonly property var nook: ({ left: 20, top: 200, width: 150 })
    readonly property var shelf: ({ left: 200, top: 200, width: 360 })
    readonly property var bench: ({ left: 200, top: 400, width: 360 })
    readonly property var sill: ({ left: 590, top: 200, width: 150 })
    function chains(): void {
        const tiles = [nook, shelf, bench, sill];
        const bound = { x: 300, y: 136, left: 9000, column: shelf, tops: null, tiles };
        // His pixels out from her middle on the shelf: the bench's end, the
        // lane he falls down beside it, and where his ink is whole past the
        // screen's edge.
        const [end, lane, edge] = [(560 - 316) / 2, 114, (760 - 316) / 2 - 10];
        // On his row, off its end into the lane between it and the floor, on
        // the floor, or on her level: never over air but in his fall.
        const grounded = on => (Math.abs(on.up + 100) < 12 && on.x <= lane)
            || (on.up < -88 && on.up > -200 && on.x > end - 44 && on.x <= lane)
            || on.up <= -200 || Math.abs(on.up) < 12;
        column = bench;
        home = { x: 300, y: 336 };
        doing = does({ tiles });
        MarginSays.letters = 2;
        until("laid out on the middle column's lower row", () => rests(2), () => {
            seen = [];
            blank = 0;
            doing = does({ sitting: false, departing: true, place: { x: 168, y: 300 }, bound });
            until("his wait for her up the middle stack planned", () => ledge.showing === null
                && ledge.stands.puppy?.waits === true, () => {
                expect("she climbs a middle column's stack: he's off his row's end, down "
                    + "the gap beside it to the floor and sat short of the screen's edge, "
                    + "never over air but in that fall and never sprung",
                    [ledge.lifted, ledge.pose, ledge.stands.puppy.x >= lane - 12,
                        seen.every(grounded), seen.some(on => on.up < -112 && on.up > -188),
                        seen.some(on => /Springing/.test(on.pose)), end > 100],
                    [-200, "puppyPostingSat", true, true, true, false, true]);
                doing = does({ sitting: false, departing: true, place: { x: 250, y: 136 },
                    bound });
                until("his way round from the floor planned", () => (ledge.showing?.steps ?? [])
                    .some(step => went(step).some(on => on.x >= edge)), () => {
                    const hid = ledge.showing.steps.find(step => !step.way
                        && step.stands.puppy?.x >= edge);
                    expect("she's whole on her top: out over the screen's edge, off the "
                        + "glass between 0.3 s and 0.8, and in at her level",
                        [hid?.ms >= 300 && hid?.ms <= 800, ledge.showing.steps
                            .every(step => went(step).every(on => Math.abs(on.y ?? 0) < 12
                                || Math.abs(on.y) > 188))], [true, true]);
                    column = shelf;
                    home = { x: 300, y: 136 };
                    doing = does({ tiles });
                    until("laid out beside her on the middle stack's upper row", () => rests(2),
                        () => {
                            expect("he was drawn all the way, whole off the glass on his way "
                                + "round, and never between her level and the floor after",
                                [blank, seen.every(grounded), seen.some(on => on.x >= edge),
                                    seen.some(on => /Springing/.test(on.pose)),
                                    seen[seen.length - 1].up, ledge.lie.length],
                                [0, true, true, false, 0, 2]);
                            expect("and by now a plan of his was cut short at a turn's room "
                                + "and made on a frame later, the thread that hears Joel's "
                                + "keys let go between (E6N55C, 2026-12-18)",
                                ledge.cutShort > 0, true);
                            MarginSays.letters = 0;
                            until("gone from the middle stack", () => ledge.showing === null
                                && !ledge.up, chainsOn);
                        });
                });
            });
        });
    }

    // The same stack with her plan too short for him to be by her before she
    // sits: no wait on the floor, the whole way round in one run (E6N55C,
    // 2026-12-18: "no stand, no hail on the floor, no slow start").
    function chainsOn(): void {
        const tiles = [nook, shelf, bench, sill];
        const bound = { x: 300, y: 136, left: 2500, column: shelf, tops: null, tiles };
        const [end, lane, edge] = [(560 - 316) / 2, 114, (760 - 316) / 2 - 10];
        const grounded = on => (Math.abs(on.up + 100) < 12 && on.x <= lane)
            || (on.up < -88 && on.up > -200 && on.x > end - 44 && on.x <= lane)
            || on.up <= -200 || Math.abs(on.up) < 12;
        column = bench;
        home = { x: 300, y: 336 };
        doing = does({ tiles });
        MarginSays.letters = 2;
        until("laid out again on the middle column's lower row", () => rests(2), () => {
            seen = [];
            blank = 0;
            doing = does({ sitting: false, departing: true, place: { x: 168, y: 300 }, bound });
            until("off the glass on his one run round", () => seen.some(on => on.x >= edge),
                () => {
                    column = shelf;
                    home = { x: 300, y: 136 };
                    doing = does({ tiles });
                    until("laid out beside her after his one run", () => rests(2), () => {
                        expect("her plan leaves him no wait: off his row's end in his stride, "
                            + "down to the floor and round in one run, drawn all the way, never "
                            + "sat, stood, squatted or sprung on his way and never over air but "
                            + "off that end and in his fall",
                            [blank, seen.every(grounded), seen.some(on => on.up <= -200),
                                seen.some(on => on.up < -12
                                    && /Sat|Wag|Squat|Landing|Springing/.test(on.pose)),
                                seen[seen.length - 1].up, ledge.lie.length],
                            [0, true, true, false, 0, 2]);
                        MarginSays.letters = 0;
                        until("gone from the middle stack again", () => ledge.showing === null
                            && !ledge.up, joins);
                    });
                });
        });
    }

    // Her wide window at the loft's level, and where niri says it for the
    // moment it takes it into a column: under the screen's foot.
    readonly property var high: ({ left: 20, top: 200, width: 720 })
    readonly property var foot: ({ left: 20, top: 600, width: 720 })
    // Whether any drawing he was seen in was a spring or a drop from
    // over the screen's top: none of the row's own fall, where an idle
    // that had him lying falls him in his drop's drawings.
    function flew(): bool {
        return seen.some(on => on.beat !== "falls"
            && /Springing|DroppingA|DroppingB/.test(on.pose));
    }
    // Whether he's drawn falling with the row, his bag off: seated, or
    // from whatever idle he was in (the rule cases hold which).
    function falling(): bool {
        return /^puppy(SettlingFalling|WaitingFalling|DroppingA|DroppingB)$/.test(ledge.pose);
    }

    // Her window is taken into the column beside it as its lower row (a
    // real niri, 2026-12-17): told under the screen's foot for a moment,
    // she with no seat, and then she falls down the upper row's face to
    // her seat on the lower. The upper row's top lies under the row at
    // its level: pile and puppy were gone in that moment, and he dropped
    // in at her seat four seconds on.
    function joins(): void {
        column = high;
        home = { x: 250, y: 136 };
        doing = does({ tiles: [high] });
        MarginSays.letters = 2;
        until("laid out on her wide window", () => rests(2), () => {
            seen = [];
            blank = 0;
            column = foot;
            home = null;
            doing = does({ place: { x: 250, y: 136 }, heard: false, tiles: [foot] });
            // Longer than the blink and the wait for the tiles together: held by no clock.
            after(600, () => {
                expect("her seat unsaid as she sits, its tile hers no longer: every tile is "
                    + "asked for, and the row lies as it lay, nothing packed",
                    [ledge.scouts, ledge.lie.length, ledge.about, ledge.showing === null, blank],
                    [true, 2, true, true, 0]);
                // A real niri, 2026-12-18: she was on a wander along her top.
                doing = does({ place: { x: 290, y: 136 }, sitting: false, heard: false,
                    tiles: [foot] });
                after(600, () => {
                    expect("and on a wander along her top with no seat said, the same: nothing "
                        + "packed and nothing gone",
                        [ledge.lie.length, ledge.about, ledge.showing === null, blank],
                        [2, true, true, 0]);
                    joined();
                });
            });
        });
    }

    function joined(): void {
        const stack = [loft, west, east];
        column = west;
        home = { x: 250, y: 336 };
        doing = does({ sitting: false, place: { x: 250, y: 200 }, tiles: stack });
        until("his wait to go round planned", () => ledge.lifted === 100
            && ledge.showing === null && ledge.stands.puppy.waits === true, () => {
            expect("she falls to her seat on the lower row: the upper row's top is his "
                + "ground, the pile packed there, and he waits to go round by the edge",
                [ledge.perch, ledge.drawnAt, ledge.leapt.hops.legs[0].leaves > 0, blank, flew()],
                [loft, { x: 250, y: 336 }, true, 0, false]);
            doing = does({ tiles: [west], heard: false });
            until("laid out beside her on the lower row", () => rests(2)
                && ledge.perch === null, () => {
                expect("she sits there: he's round by the screen's edge to her, never gone "
                    + "and never by the screen's top", [blank, flew(), ledge.drawnOn],
                    [0, false, west]);
                closes();
            });
        });
    }

    // Her last window is closed under her (a real niri, 2026-12-17): she
    // falls to the floor of her emptied workspace. The pile and he hung
    // in the air where the window was, he packed there and sprang off
    // the screen's top. The row goes down beside her as one piece, lands
    // with her and lies there as it lay.
    function closes(): void {
        const lay = [ledge.lie, ledge.bagAt, ledge.puppyAt];
        const drop = { x: 250, y: 536, left: 900, column: null, tops: null, tiles: [] };
        seen = [];
        blank = 0;
        column = null;
        home = null;
        const falls = y => does({ sitting: false, departing: true, bound: drop,
            place: { x: 250, y }, tiles: [] });
        doing = falls(340);
        after(50, () => {
            expect("its ground gone as she falls: the row is beside her, all as it lay, he "
                + "in his fall",
                [ledge.drawnAt, [ledge.lie, ledge.bagAt, ledge.puppyAt], falling(),
                    ledge.showing],
                [{ x: 250, y: 340 }, lay, true, null]);
            doing = falls(450);
            after(50, () => {
                expect("and beside her further down, nothing packed",
                    [ledge.drawnAt, ledge.lie.length], [{ x: 250, y: 450 }, 2]);
                // Down on the floor she's in her landing a while, bound there
                // yet (a real niri, 2026-12-17: he packed for a seat he lay at).
                doing = falls(536);
                after(400, () => {
                    home = { x: 250, y: 536 };
                    doing = does({ place: { x: 250, y: 536 }, tiles: [] });
                    until("landed on the floor with her", () => rests(2)
                        && ledge.fall === null && ledge.drawnAt.y === 536, () => {
                        expect("she sits on the floor: the row landed with her, he down on "
                            + "his haunches, shaking it off and then sat as he was, the pile "
                            + "as it lay, nothing packed as she landed",
                            [ledge.drawnAt, [ledge.lie, ledge.bagAt, ledge.puppyAt], blank,
                                flew(), seen.some(on => /Landing$/.test(on.pose)),
                                seen.filter(on => on.beat === "shakes").every(on =>
                                    /^puppySettlingShaking[AB]$/.test(on.pose)),
                                seen.some(on => on.beat === "shakes"),
                                seen.every(on => ["falls", "lands", "shakes", ""]
                                    .includes(on.beat))],
                            [{ x: 250, y: 536 }, lay, 0, false, true, true, true, true]);
                        drops();
                    });
                });
            });
        });
    }

    // The lower row of a stack is closed under her, the upper grown into
    // its place (a real niri, 2026-12-17): she rides the growing window's
    // edge down to the floor, walks it to the column's side and climbs.
    // He packed on a top that was gone, behind the grown window, and flew
    // out of its side. The row goes down beside her, under that edge; on
    // the floor, which is no seat with a window left, he packs and goes
    // round by the screen's edge to her top.
    function drops(): void {
        const grown = { left: 20, top: 200, width: 344 };
        const stack = [loft, west];
        column = west;
        home = { x: 250, y: 336 };
        doing = does({ tiles: stack });
        until("laid out on the lower row", () => rests(2) && ledge.drawnAt.y === 336, () => {
            const up = { x: 250, y: 136, left: 9000, column: grown, tops: null, tiles: [grown] };
            const goes = place => does({ sitting: false, departing: true, bound: up, place,
                tiles: [grown] });
            seen = [];
            blank = 0;
            column = null;
            home = null;
            doing = goes({ x: 250, y: 440 });
            after(50, () => {
                expect("the row rides down beside her under the growing window's edge",
                    [ledge.drawnAt, ledge.lie.length, falling()], [{ x: 250, y: 440 }, 2, true]);
                doing = goes({ x: 250, y: 536 });
                after(50, () => {
                    doing = goes({ x: 300, y: 536 });
                    until("his wait on the floor planned", () => ledge.lifted === -200
                        && ledge.showing === null && ledge.stands.puppy.waits === true, () => {
                        expect("landed on the floor as she walks on: he packs there and "
                            + "waits to go round by the screen's edge, by no spring",
                            [ledge.perch.floors, ledge.drawnAt, blank, flew(),
                                ledge.leapt.hops.legs[0].leaves > 0],
                            [true, { x: 250, y: 136 }, 0, false, true]);
                        column = grown;
                        home = { x: 250, y: 136 };
                        doing = does({ tiles: [grown], heard: false });
                        until("laid out beside her on the grown window", () => rests(2)
                            && ledge.drawnOn?.top === 200 && ledge.perch === null, () => {
                            expect("she sits on the grown window's top: he's out over the "
                                + "edge at the floor and in at her level, never gone",
                                [blank, flew(), ledge.drawnOn, seen.some(on => on.up < -150),
                                    seen[seen.length - 1].up], [0, false, grown, true, 0]);
                            empties();
                        });
                    });
                });
            });
        });
    }

    // Her seat unsaid as she sits there yet, the top under the row
    // standing: the row lies as it lay for as long as that lasts, nothing
    // packed (Grounds.reads). Away, in the overview or a shared screen,
    // she has no place, and the row is gone with her as ever, once her
    // seat has been unsaid for longer than a blink (Letters.BLINKS).
    function empties(): void {
        const grown = { left: 20, top: 200, width: 344 };
        seen = [];
        blank = 0;
        home = null;
        column = null;
        doing = does({ place: { x: 250, y: 136 }, tiles: [grown] });
        after(700, () => {
            expect("her seat unsaid as she sits, its ground standing: the row lies as it "
                + "lay, nothing packed and nothing gone",
                [ledge.about, ledge.lie.length, ledge.showing, blank, seen.length],
                [true, 2, null, 0, 0]);
            doing = does({ place: null, tiles: [grown] });
            after(400, () => {
                expect("she's away, her seat unsaid for longer than a blink: the row is "
                    + "gone with her", [ledge.about, ledge.lie.length], [false, 0]);
                strands();
            });
        });
    }

    // Her window is taken into a column as he runs the last of his way to
    // her (a real niri under load, 2026-12-17): told at the screen's foot
    // until niri has laid the column out, she sat with no seat said. On
    // main he was gone in that frame; then he ran on, hailed and stood
    // where no window was until she moved. Sat unsaid she has changed
    // nothing: his top standing, his run plays on; gone, he falls where he
    // is, bag on, onto what's under him, and is held there while she sits.
    function strands(): void {
        column = east;
        home = { x: 474, y: 336 };
        tile = { id: 2, column: 2, row: 1, left: 396, top: 400, width: 344, height: 200 };
        doing = does({ tiles: [west, east] });
        until("laid out on the east window", () => rests(2), () => {
            doing = does({ sitting: false, departing: true, bound });
            until("his run to the west window planned", () => (ledge.showing?.steps ?? [])
                .some(step => step.beat === "follows" && step.way), () => {
                column = west;
                home = { x: 98, y: 336 };
                tile = { id: 1, column: 1, row: 1, left: 20, top: 400, width: 344, height: 200 };
                doing = does({});
                until("in the air over the gap to her", () => ledge.lifted > 0,
                    () => until("down and running on her top", () => ledge.lifted === 0
                        && ledge.beat === "follows" && ledge.puppyAt < 110, stranded));
            });
        });
    }

    function stranded(): void {
        const [run, sat] = [ledge.showing, { x: 98, y: 336 }];
        seen = [];
        blank = 0;
        column = foot;
        home = null;
        doing = does({ place: sat, heard: false, tiles: [foot] });
        after(50, () => {
            doing = does({ place: sat, tiles: [west, east, foot] });
            after(120, () => {
                expect("her seat unsaid as she sits and his top standing: every tile is "
                    + "asked for and his run plays on, not cut and not held in a stride",
                    [ledge.showing === run, ledge.beat, ledge.scouts, ledge.puppyAt < 85],
                    [true, "follows", true, true]);
                const at = ledge.puppyAt;
                doing = does({ place: sat, tiles: [east, foot] });
                // The ledge settles in the turn after her screen's word, a stride on at the most.
                after(40, () => {
                    const from = ledge.puppyAt;
                    expect("his top gone from the glass: he falls at once where he is, his "
                        + "bag on, in his drop",
                        [ledge.beat, ledge.pose, at - from >= 0 && at - from <= 2, ledge.showing],
                        ["falls", "puppyPostingDroppingA", true, null]);
                    until("landed on the floor under him", () => ledge.showing === null
                        && ledge.beat === "" && ledge.drawnAt.y === 536, () => after(700, () => {
                        expect("he lands on the floor under him, stood with his bag on, and "
                            + "is held there for as long as she sits unsaid: never gone, and "
                            + "never by the screen's top",
                            [ledge.pose, ledge.puppyAt, ledge.drawnOn.floors, ledge.lifted,
                                blank, flew()],
                            ["puppyPostingB", from, true, 0, 0, false]);
                        perches();
                    }));
                });
            });
        });
    }

    // The lower row closed under her as it comes round to her, the window
    // over it grown down into the place. In over the screen's edge on
    // the last of its way round, it's on her row and no longer on the
    // ground it came from, so it falls from there like any puppy afoot.
    function perches(): void {
        const [upper, lower] = [{ x: 250, y: 136 }, { x: 250, y: 336 }];
        column = loft;
        home = upper;
        tile = { id: 1, column: 1, row: 1, left: 20, top: 200, width: 344, height: 200 };
        doing = does({ place: { x: 98, y: 336 }, sitting: false, tiles: [loft, west] });
        after(300, () => {
            doing = does({ tiles: [loft, west] });
            until("laid out on the upper row from the floor", () => rests(2)
                && ledge.perch === null, () => {
                expect("her seat said on a row whose end is by the screen's edge, he's up "
                    + "from the floor round by that edge: never by the screen's top",
                    [blank, flew(), ledge.drawnOn], [0, false, loft]);
                column = west;
                home = lower;
                doing = does({ sitting: false, place: { x: 250, y: 200 }, tiles: [loft, west] });
                until("his wait to go round to the lower row planned", () => ledge.lifted === 100
                    && ledge.showing === null && ledge.stands.puppy.waits === true, () => {
                    doing = does({ tiles: [loft, west] });
                    until("in over the edge and running to her on her row", () => ledge.lifted === 0
                        && ledge.perch !== null && ledge.beat === "follows" && ledge.puppyAt < 96
                        && /Posting[A-D](On)?$/.test(ledge.pose), () => perched(lower));
                });
            });
        });
    }

    function perched(sat: var): void {
        const out = { left: 396, top: 200, width: 344 };
        const down = { x: 250, y: 536, left: 900, column: null, tops: null, tiles: [loft, out] };
        seen = [];
        blank = 0;
        column = null;
        home = null;
        doing = does({ place: sat, sitting: false, departing: true, bound: down,
            tiles: [loft, out] });
        after(40, () => {
            expect("round by the edge and running to her on her row, that row closed under "
                + "them: he falls at once, his bag on, and the ground he came round from is "
                + "his no longer",
                [ledge.beat, ledge.pose, ledge.perch], ["falls", "puppyPostingDroppingA", null]);
            until("landed on the floor under her old row", () => ledge.showing === null
                && ledge.beat === "" && ledge.drawnAt.y === 536, () => floored(out));
        });
    }

    // She's down on the floor too, her seat said on the window beside,
    // and between him and the edge he'll go round by, her middle 112 of
    // his pixels short of her seat to be.
    function floored(out: var): void {
        column = out;
        home = { x: 474, y: 136 };
        tile = { id: 3, column: 2, row: 1, left: 396, top: 200, width: 344, height: 400 };
        doing = does({ place: { x: 250, y: 536 }, sitting: false, tiles: [loft, out] });
        until("his wait on the floor planned", () => ledge.showing === null
            && ledge.stands.puppy?.waits === true, () => {
            expect("she on the floor before him, where he'd wait his run-up short of the "
                + "edge: he's never past her, stood the bag's place short of her on his side",
                [ledge.side, ledge.puppyAt + 32 + 44, ledge.lifted], [1, -112, -200]);
            doing = does({ tiles: [loft, out] });
            until("laid out by her seat on the window beside", () => rests(2)
                && ledge.perch === null, () => {
                expect("from the floor he runs under her column to the screen's edge her "
                    + "top's end is by, and in at her level: never gone, and never by the "
                    + "screen's top", [blank, flew(), ledge.drawnOn], [0, false, out]);
                borne(out);
            });
        });
    }

    // Her own window moved with her on it (a real niri, 2026-12-18: put
    // out of its stack, she rode it and pile, bag and puppy fell to the
    // floor): she's borne to its new place on niri's spring, and the row
    // is on that window. The ride's last frame is short of where the
    // window rests, as a real niri's was by 148 px: she's set down there
    // borne no longer, turning on the spot, and the row with her.
    function borne(out: var): void {
        const lay = [ledge.lie, ledge.bagAt, ledge.puppyAt];
        const rides = place => does({ place, sitting: false, borne: true, tiles: [loft, west] });
        seen = [];
        blank = 0;
        column = west;
        home = { x: 98, y: 336 };
        tile = { id: 3, column: 1, row: 2, left: 20, top: 400, width: 344, height: 200 };
        // Her seat said there and every tile heard before she's off with it, longer
        // than any blink: a slow niri's was, and the row fell from under her.
        doing = does({ place: { x: 474, y: 136 }, tiles: [loft, west] });
        after(600, () => {
            const bided = [ledge.drawnAt, falling(), ledge.fall, ledge.beat];
            doing = rides({ x: 474, y: 136 });
            doing = rides({ x: 286, y: 236 });
            after(40, () => {
                expect("her own window moved with her sat on it and the row laid: it holds "
                    + "where she sits until she's off with it, then "
                    + "the row is beside her as she's borne, all as it lay, nothing fallen "
                    + "and nothing packed",
                    [bided, ledge.drawnAt, [ledge.lie, ledge.bagAt, ledge.puppyAt], falling(),
                        ledge.fall, ledge.beat],
                    [[{ x: 474, y: 136 }, false, null, ""], { x: 286, y: 236 }, lay, false,
                        null, ""]);
                // Borne no longer a word before her last place, as niri said it.
                doing = does({ place: { x: 97.1, y: 335.4 }, sitting: false,
                    tiles: [loft, west] });
                doing = does({ place: { x: 98, y: 336 }, sitting: false, tiles: [loft, west] });
                after(40, () => {
                    doing = does({ tiles: [loft, west] });
                    after(600, () => {
                        expect("and set down with her where her window rests, on its tile: "
                            + "nothing packed, nothing gone, no gesture begun for it",
                            [ledge.drawnAt, [ledge.lie, ledge.bagAt, ledge.puppyAt], blank,
                                ledge.drawnOn, seen.some(on =>
                                    /^(packs|sweeps|loads|falls|lands|follows|goes)$/
                                        .test(on.beat))],
                            [{ x: 98, y: 336 }, lay, 0, west, false]);
                        aboard();
                    });
                });
            });
        });
    }

    // And the puppy afoot on her top as her window goes: up to the row
    // above after her, round by the edge, and that window put out to the
    // column beside as it runs to her along it.
    function aboard(): void {
        const rides = place => does({ place, sitting: false, borne: true, tiles: [west, east] });
        column = loft;
        home = { x: 250, y: 136 };
        tile = { id: 1, column: 1, row: 1, left: 20, top: 200, width: 344, height: 200 };
        doing = does({ sitting: false, place: { x: 98, y: 200 }, tiles: [loft, west] });
        until("his wait to go round to the upper row planned", () => ledge.showing === null
            && ledge.stands.puppy?.waits === true, () => {
            doing = does({ tiles: [loft, west] });
            until("in over the edge and running to her on the upper row", () => ledge.lifted === 0
                && ledge.perch !== null && ledge.beat === "follows"
                && /Posting[A-D](On)?$/.test(ledge.pose), () => {
                const run = ledge.showing;
                seen = [];
                blank = 0;
                column = east;
                home = { x: 626, y: 336 };
                tile = { id: 1, column: 2, row: 1, left: 396, top: 400, width: 344, height: 200 };
                doing = rides({ x: 250, y: 136 });
                // Longer than her seat may be unsettled, as niri's spring is.
                after(90, () => {
                    doing = rides({ x: 438, y: 236 });
                    after(90, () => {
                        expect("afoot on her top as her window is put out with her on it: "
                            + "he rides it too, his run to her playing on, nothing fallen, "
                            + "and the ground he came round from is his no longer",
                            [ledge.drawnAt, ledge.showing === run, ledge.beat, ledge.fall,
                                ledge.perch],
                            [{ x: 438, y: 236 }, true, "follows", null, null]);
                        // Set down where her window rests, past the ride's last frame.
                        doing = does({ place: { x: 625.1, y: 335.4 }, sitting: false,
                            tiles: [west, east] });
                        doing = does({ place: { x: 626, y: 336 }, sitting: false,
                            tiles: [west, east] });
                        after(40, () => {
                            doing = does({ tiles: [west, east] });
                            until("laid out by her where her window rests", () => rests(2), () => {
                                expect("and he lays the pile by her there: never fallen, never "
                                    + "gone, never by the screen's top",
                                    [blank, flew(), seen.some(on => on.beat === "falls"),
                                        ledge.drawnOn], [0, false, false, east]);
                                strolled();
                            });
                        });
                    });
                });
            });
        });
    }
}
