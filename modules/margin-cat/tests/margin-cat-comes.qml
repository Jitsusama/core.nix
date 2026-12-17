// The puppy coming in behind the margin's cat as she moves between
// workspaces (Joel, 2026-12-15: "i also think he should have like a
// mailbag and follow after the kitty when I move windows and shit like
// that"): gone with the pile as her workspace slid off, it's in over
// the end of her new top she came by while she walks her last stretch,
// and trails her to her seat, as MarginCatComes.js has it, in Qt's own
// engine. margin-cat-ledge-view.qml holds that the view asks for it.
import QtQuick
import "Cases.js" as Cases
import "Ledge.js" as Ledge
import "MarginCatComes.js" as Comes
import "MarginCatFollows.js" as Follows
import "MarginCatLetters.js" as Letters
import "MarginCatMail.js" as Mail
import "MarginCatPosts.js" as Posts
import "MarginCatTrots.js" as Trots

QtObject {
    Component.onCompleted: {
        const failures = Cases.failed(expect => {
            heads(expect);
            trails(expect);
            closes(expect);
        });
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // His laptop's screen, 1,440 by 900, a pixel of the puppy's one of
    // its own and her square 32 as his is: two columns a gap of 32
    // apart, as far from the screen's edges and under its top.
    readonly property var tiles: ({
        west: { left: 32, top: 32, width: 672 },
        east: { left: 736, top: 32, width: 672 }
    })
    function laidOn(tile: string, x: real): var {
        return { seat: { x, y: 0 }, wide: 32, pixel: 1, across: 1440, corner: null, count: 3,
            column: tiles[tile] };
    }
    // His coming behind her to her seat at `seat` on a `tile`'s top as
    // she walks to it from `from`, a letter `waited` on or not: the
    // ledge as it lies there, his showing, every frame of it and the
    // frame she sits in.
    function coming(tile: string, seat: real, from: real, waited: bool): var {
        const head = Comes.heads(laidOn(tile, seat), { x: from, y: 0 }, 0);
        const lies = Letters.laid(Object.assign(laidOn(tile, seat), { side: head.side }));
        const at = { slowdown: 1, ends: lies.ends, back: lies.back, closed: lies.closed,
            screen: lies.screen };
        const sits = head.her / 2;
        const showing = Posts.shows(Object.assign(Mail.bare(), { seen: 3 }),
            Ledge.want(0, false, { laid: false, after: true, along: "trails" }),
            Object.assign({ chase: { her: head.her, pace: 2, left: sits * Trots.TICK,
                trails: true, side: head.side, waited, gaps: [] } }, at));
        const all = [];
        for (const on of Ledge.drawn(showing)) {
            for (let more = Math.round(on.ms / Trots.TICK); more > 0; more -= 1)
                all.push(on.stands);
        }
        // How far behind her middle his drawing begins, at the nearest, as she walks.
        const behind = all.map((stands, frame) => stands.puppy === null || frame >= sits ? 1e9
            : stands.puppy.x - head.her * (1 - (frame + 1) / sits));
        return { head, lies, at, showing, all, sits, least: Math.min.apply(null, behind) };
    }
    function told(all: var): var {
        return all.map(stands => (stands.puppy?.pose ?? "").replace(/^puppy(Posting|Bearing)?/, ""))
            .filter((pose, at, poses) => at === 0 || pose !== poses[at - 1]);
    }

    // Where he can come in behind her: she's whole on her seat's top
    // and walking to it, the end behind her is within a bound of the
    // screen's edge, and that side of her seat has room for him.
    function heads(expect) {
        const there = (tile, seat, place, kept) => Comes.heads(laidOn(tile, seat), place, kept);
        expect("she's whole on her new top and walks to her seat: he comes by the end behind "
            + "her, the pile to lie on the side she came from",
            [there("east", 1000, { x: 1340, y: 0 }, 0), there("west", 300, { x: 60, y: 0 }, 0)],
            [{ side: 1, her: 340 }, { side: -1, her: 240 }]);
        expect("not while she's off that top, climbing to it or hanging over its end, nor "
            + "once she's at her seat",
            [there("east", 1000, { x: 1340, y: 40 }, 0), there("east", 1000, { x: 1390, y: 0 }, 0),
                there("east", 1000, { x: 1000, y: 0 }, 0)], [null, null, null]);
        expect("nor where the end she came by is out in the screen and not at its edge, or "
            + "her seat is too near that end for the pile, his bag and him",
            [there("west", 300, { x: 600, y: 0 }, 0), there("east", 800, { x: 760, y: 0 }, 0),
                there("east", 1300, { x: 1370, y: 0 }, 0)], [null, null, null]);
        expect("coming already, he comes on by that side however she walks",
            [there("east", 1000, { x: 990, y: 0 }, 1)], [{ side: 1, her: -10 }]);
    }

    // In over the end of her top she came by, and after her at her pace.
    function trails(expect) {
        const came = coming("east", 1000, 1340, false);
        const drawn = came.all.filter(stands => stands.puppy !== null);
        const air = drawn.filter(stands => stands.puppy.lifted > 0);
        const ground = drawn.slice(drawn.indexOf(air[air.length - 1]) + 1);
        expect("gone with the pile, he's in behind her on her last stretch: unseen until "
            + "she's far enough along, then in a jump over the gap from the screen's edge",
            [came.showing.steps.map(step => step.beat).filter((beat, at, beats) =>
                at === 0 || beat !== beats[at - 1]), came.all.length - drawn.length,
                told(drawn).slice(0, 4), air.length, air[0].puppy.x, air[air.length - 1].puppy.x,
                Math.max.apply(null, air.map(stands => stands.puppy.lifted)),
                came.showing.steps.find(step => step.way).past],
            [["trails", "follows", "hails"], 4, ["Leaping", "Tucked", "Reaching", "Landing"], 19,
                421, 360, Follows.LEAPS.rises, 1]);
        expect("he trails her at her pace, never within 62 pixels of her as she walks, and "
            + "halts at the bag's place with his bag on under a second after she sits",
            [ground.every((stands, at) => at === 0
                || ground[at - 1].puppy.x - stands.puppy.x <= 2), came.least >= Mail.OVER + 16,
                came.least, came.all.length - came.sits, came.showing.done.puppy,
                came.showing.steps[came.showing.steps.length - 1].rest],
            [true, true, 66, 45, { pose: Mail.DRAWN.posts[Trots.STOOD], x: Mail.OVER, faces: -1,
                set: "laden" }, true]);
        const sat = Posts.shows(came.showing.done, Ledge.want(3, false, { side: 1 }), came.at);
        expect("she sits and he lays the pile out beside her, on the side she came from",
            [Ledge.beats(sat).slice(0, 2), sat.done.lie, sat.done.side, sat.done.puppy.set],
            [["unloads", "unpacks"], [14, 19, 24], 1, "sat"]);
        const bore = coming("east", 1000, 1340, true);
        const held = Posts.shows(bore.showing.done, Ledge.want(3, true, { side: 1 }), bore.at);
        expect("somebody waiting, that letter is in his jaws from the screen's edge to her "
            + "seat, and held out as he sits",
            [told(bore.all.filter(stands => stands.puppy !== null)).slice(0, 4),
                bore.all.every(stands => (stands.puppy === null) === (stands.held === null)),
                bore.showing.done.held, Ledge.beats(held), held.done.offers, held.done.lie],
            [["Leaping", "Tucked", "Reaching", "Landing"], true,
                Mail.jaws(Mail.OVER, Mail.CARRIED), ["unloads", "sweeps", "sits", "offers"], true,
                [14, 19]]);
    }

    // She's far along her top already as he comes: he gallops to close,
    // and is down to her pace before he's within 240 pixels of her.
    function closes(expect) {
        const came = coming("east", 800, 1100, false);
        const poses = told(came.all.filter(stands => stands.puppy !== null));
        expect("far behind her he gallops out of his landing to close, and trots at her "
            + "pace from 240 pixels behind her",
            [poses.slice(0, 5), came.least >= Trots.FAR, came.showing.done.puppy.x],
            [["Leaping", "Tucked", "Reaching", "Landing", "BoltingD"], true, Mail.OVER]);
    }
}
