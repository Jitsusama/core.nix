// What lies on the ledge beside one screen's margin cat (MarginCatScreen.qml
// makes one): a letter for each thing that's for Joel, fanned in one pile on
// her ground line, the puppy's mailbag past the pile, and the puppy, which
// brings every letter (Joel, 2026-12-14: "I want to make sure that things
// don't ever just pop into view, I want them to be brought in"; and
// 2026-12-15, of the puppy that rose from behind the windows' edge where she
// sat: "i hate how he just appears when the kitty picks a spot, and he just
// starees at me. i also think he should have like a mailbag and follow after
// the kitty when I move windows"). The margin says how many and whether one
// is waited on (MarginSays.qml), each as soon as it's true, whether he's
// typing or not, and this waits on her seat, and its puppy on the visit at
// play ending, never on his typing (Joel, 2026-12-14: "I really don't want
// my typing stopping anything"): neither this nor its scripts name what
// hears his keys, which the margin's check reads them for
// (the-margins-things-stand-level). What her screen hands this, her seat,
// what she's doing and the visit, that check doesn't read, since
// MarginCatScreen.qml hears his keys for her play. MarginCatLetters.js
// works out where each thing lies, MarginCatPosts.js what the puppy does to
// get it there, and this plays that: in the cat's own pixels, the letters in
// a made thing's shades and the puppy and its bag in an animal's, a frame
// each time the screen draws while the puppy is about and none while it
// rests. They lie where she sits, on her window or on the floor of an empty
// workspace, drawn no further out than her top goes; the puppy alone is
// drawn past it, over the screen's edge or down from over its top on its
// way in and out; and where she's gone, in fullscreen, the overview or a
// shared screen, they're gone with her, on the surface that draws her.
pragma ComponentBehavior: Bound
import qs
import QtQuick
import "MarginCat.js" as MarginCat
import "MarginCatComes.js" as Comes
import "MarginCatFollows.js" as Follows
import "MarginCatHops.js" as Hops
import "MarginCatLeaps.js" as Leaps
import "MarginCatLetters.js" as Letters
import "MarginCatMail.js" as Mail
import "MarginCatPosts.js" as Posts
import "MarginCatRests.js" as Rests
import "MarginCatTrots.js" as Trots
import "MarginCatWaits.js" as Waits
import "../Pixels.js" as Pixels

Item {
    id: ledge

    // Each of her drawing's pixels and the screen's to a logical one, her
    // size and the screen's width, as her screen has them.
    required property real pixel
    required property real ratio
    required property real wide
    required property real across
    // Her seat on the window she sits on, or on the floor, that window's
    // tile, or null, and what she does now, as Letters.holds takes it.
    required property var home
    required property var column
    required property var doing
    // Whether the launcher's card is up, under which nothing moves, and
    // whether the puppy is at play with her, since there is one puppy.
    required property bool carded
    required property bool visited
    // Whether she's asleep or kept still (Do Not Disturb, a call, the lock,
    // no screen that draws her): the puppy idles for nobody then, as she
    // "sleeps rather than playing for an empty room" (MarginCat.qml), so
    // the shell draws nothing while nothing shows and behind the lock
    // (vm-desktop-shows-then-rests). What comes still comes: a letter is
    // brought, laid and taken up as ever.
    required property bool unwatched

    // What the margin says: how many letters, and whether somebody waits
    // on his answer to one.
    readonly property int asked: MarginSays.letters
    readonly property bool waited: MarginSays.waited
    // The corner the made things stand in, which her room ends before.
    readonly property var corner: Letters.corner({
        across,
        gap: Theme.gap,
        inside: Theme.space.rung.mark,
        wide: MarginSays.corner,
        pixel
    })

    // Where the ledge is laid, her seat as it was laid there, or null, and
    // where it's drawn, which is there until the puppy has packed up and
    // gone, so it goes from where it lay, on the column it lay on
    // (Letters.bears), which is kept for as long as she sits there.
    property var laidAt: null
    property var drawnAt: null
    property var drawnOn: null
    // The way she was last going across the screen (Letters.trails), the
    // side she came to her seat from, and the side she left the ledge's top
    // by, null while she's on it yet (Letters.went): the puppy comes in by
    // the one end and goes out by the other, after her.
    property var trail: ({ x: null, way: 0 })
    property int came: 0
    property var wentBy: null
    // How the ledge stands (Mail.bare), whole for what's planned from it,
    // and by its parts for what's drawn, each set only as it changes, so
    // a puppy stepping lays no letter out again.
    property var stands: Mail.bare()
    property int side: 0
    property var lie: []
    property real shut: -1
    property string pose: ""
    property real puppyAt: 0
    // How far up off her ground the puppy is, in the air on its way in or
    // out, and the end of her top it's drawn past then, to the screen's
    // edge (1 the pile's side, -1 her other, 0 neither): Posts.strode.
    property real lifted: 0
    property int past: 0
    property int faces: -1
    property var held: null
    property real bagAt: -1
    property string beat: ""
    // The showing under way (Posts.shows), or null at rest, and what it
    // was planned for, so the same want plans nothing again.
    property var showing: null
    property string wantedFor: ""
    // What's kept of the ground sliding under the row (Letters.rides),
    // and how far into its showing the puppy was as the clock last
    // started, in ms: held through a slide, it goes on from the drawing
    // it was on.
    property var rode: ({ on: false, moved: false })
    property real since: 0
    // Her seat to be as her screen last said it (`doing.bound`), and when
    // it was heard, by the clock: the ms till she sits are counted from
    // then, and it's kept once she has sat, since the tops she crossed
    // are his way after her yet.
    property var heard: ({ bound: null, at: 0 })
    // How many frames running she has been bound elsewhere than where
    // the puppy runs to (strays()).
    property int strayed: 0
    // The tile the puppy stands on yet where her way climbed and the
    // ledge is drawn at her seat to be, on another: it may float or lie
    // part off the glass, and so be none of the tiles she tells.
    property var perch: null
    // Its way to her seat to be where her way climbed, as last found
    // (Hops.heads), and that seat.
    property var leapt: null
    // Her seat to be on the top the puppy waited on, where she turned
    // back to it (Hops.back): its way to her is along that one top.
    property string backed: ""
    // Her seat to be on the workspace she moves to, where the puppy
    // comes in behind her on her last stretch to it (Comes.heads).
    property string tailed: ""
    // Whether the pile it had went with a workspace that slid off: its
    // next coming is along the tops, as a first one is (Comes.enters).
    property bool slidOff: false
    // Whether the last thing it did of its own at rest was a larger one,
    // after which its next is small and its rest long (Rests.eases), and
    // when its last larger one ended, by the clock: lain down it lies on
    // from then, and with a letter out it wags no more for a while.
    property bool calm: false
    property real largeAt: 0
    // When it last set off from its seat to fetch what came as it held
    // one out, and how long until it may again (Posts.fetches).
    property real fetchedAt: 0
    property real fetchEvery: Posts.FETCHES

    // Whether anything is on the ledge, and whether the puppy is about on
    // it, which her screen holds its visit at play off for, since there
    // is one puppy: it's still trotting out for some seconds after the
    // last letter went.
    readonly property bool up: stands.puppy !== null || stands.lie.length > 0
    readonly property bool about: stands.puppy !== null
    // Whether the puppy has just come to her or looks up at her from its
    // seat, the two moments her screen has her look over at it, so the
    // two are in one scene.
    readonly property bool hails: beat === "hails" || beat === "looks"
    // Whether the puppy stands at rest with its bag on and the pile in it.
    readonly property bool packed: showing === null && stands.puppy?.set === "laden"
    // The ledge as it lies on the side it's on, and as it would on
    // either, which it takes only with nothing on it.
    readonly property var lies: laid(side)
    readonly property var free: laid(0)
    // What she keeps off as she plays and wanders, the corner and the ledge.
    readonly property var keeps: Letters.kept(home, across, corner, lies?.spans ?? null)
    // The stretch of the screen it's drawn within, and within that the
    // stretch lying letters are, on her side of the bag's lip as they go
    // under it.
    readonly property var within: lies?.top ?? { from: 0, to: 0 }
    readonly property real lip: lies && shut >= 0
        ? lies.middle + side * shut * lies.pixel : side > 0 ? within.to : within.from
    // The stretch the puppy is drawn within, and the letter in its jaws:
    // her top, and on to the screen's edge past the end it bounds over.
    readonly property var reach: ({
        from: past * side < 0 ? 0 : within.from,
        to: past * side > 0 ? across : within.to
    })

    // Said as a letter comes to lie or goes, or the puppy changes its
    // pose, so her report says what's drawn (says()).
    signal changed()

    function laid(held: int): var {
        // As the ground slides it's on the column it lay on, whatever
        // she's over by then on the workspace coming in.
        return Letters.laid(Object.assign(laidOn(drawnAt), {
            column: rode.on ? drawnOn : Letters.bears(drawnAt, home, column, drawnOn),
            side: held
        }));
    }

    // What a ledge at `seat` on her window is laid from (Letters.laid).
    function laidOn(seat: var): var {
        return { seat, wide, pixel, column, across, corner, count: asked };
    }

    // What her report says of the ledge (Letters.said).
    function says(): var {
        return Letters.said(stands, lies, asked);
    }

    // How it now stands, `now` (Posts.frame), each part set as it changes.
    function stood(now: var): void {
        const puppy = now.puppy;
        const tells = now.lie.length !== lie.length || (puppy?.pose ?? "") !== pose
            || (now.beat ?? "") !== beat || now.offers !== stands.offers;
        if (JSON.stringify(now.lie) !== JSON.stringify(lie))
            lie = now.lie;
        if (JSON.stringify(now.held) !== JSON.stringify(held))
            held = now.held;
        side = now.side;
        shut = now.shut ?? -1;
        pose = puppy?.pose ?? "";
        puppyAt = puppy?.x ?? 0;
        lifted = puppy?.lifted ?? 0;
        past = puppy?.past ?? 0;
        faces = puppy?.faces ?? -1;
        bagAt = now.bag ?? -1;
        beat = now.beat ?? "";
        stands = now;
        if (puppy !== null && slidOff)
            slidOff = false;
        if (tells)
            changed();
    }

    // What the theme's motion gives a showing, and how far out her top
    // ends where it's drawn, on the pile's side and on her other, which
    // of those is no end to go by, and how far off the screen's edges are;
    // with a roll, which its fixed times are spread by (Rests.spread).
    function paced(): var {
        return { slowdown: Theme.motion.slowdown, ends: lies?.ends ?? 0, back: lies?.back ?? 0,
            closed: lies?.closed, screen: lies?.screen, roll: Math.random(),
            glass: Trots.hers(pixel) / Trots.STEP };
    }

    // Sat at ease with nothing to do, its head goes after her as she
    // plays in sight of it, up at her hop and about on its seat where
    // she's gone past it (Rests.heeds): only as she moves, so it costs
    // a still desk nothing.
    function heeds(now: var): void {
        if (showing !== null || carded || unwatched || !now.place || drawnAt === null)
            return;
        const turned = Rests.heeds(stands.puppy,
            { out: ahead(now.place), up: (drawnAt.y - now.place.y) / lies.pixel });
        if (turned !== null && turned !== (stands.puppy.minds ?? ""))
            shows(Rests.turns(stands, turned, paced()));
    }

    // Sat with its bag on as it waits for her, its head goes after her
    // as she rises over its top and comes down (Waits.looks).
    function gazes(now: var): void {
        if (showing !== null || carded || unwatched || !now.place || drawnAt === null)
            return;
        const looked = Waits.looks(stands, (drawnAt.y - now.place.y) / lies.pixel, paced());
        if (looked !== null)
            shows(looked);
    }

    // Her seat to be where the puppy can run after her to it in sight,
    // as she does `now`: the one her screen says, or the one it last
    // said once she has sat there, `laid`.
    function bound(now: var, laid: var): var {
        const said = now.bound ?? null;
        const key = one => one === null ? "" : [one.x, one.y, one.left].join();
        if (said !== null && key(said) !== key(heard.bound))
            heard = { bound: said, at: Date.now() };
        const kept = laid !== null && heard.bound !== null && Letters.there(laid, heard.bound);
        return said ?? (kept ? heard.bound : null);
    }

    // How far out her middle is from the seat the ledge is drawn at, on
    // the pile's side, in the puppy's pixels.
    function ahead(place: var): real {
        return ((place.x + wide / 2 - lies.middle) * lies.side) / lies.pixel;
    }

    // Whether the puppy's next drawing, `next` (Posts.frame), would have
    // it nearer her than the bag's place is from her seat as it runs
    // after her, or before her: what her plan said of her way is only a
    // plan, and she may tarry on it. It's held in the drawing it's in
    // until she's on, never in the air. On its own top yet, another
    // than hers and she not on hers, striding after her to the end she
    // leaves by, it's held the same, whichever
    // way that is, until she's a whole square over that top or under
    // it: until she has passed it, and then the bag's place behind
    // her, so its square and hers never touch as she goes over the
    // corner (Waits.clears).
    function crowds(next: var): bool {
        const one = doing.bound ?? null;
        if (next.beat !== "follows" || one === null || !doing.place || lies === null
            || drawnAt === null || !Letters.there(drawnAt, one))
            return false;
        const her = ahead(doing.place);
        const up = next.puppy.lifted ?? 0;
        const inward = next.puppy.x < puppyAt && next.puppy.x < her + Mail.OVER;
        if (up === 0)
            return inward;
        if (perch === null || Waits.landed(doing.place, one, wide))
            return false;
        const way = Math.sign(next.puppy.x - puppyAt);
        if (next.puppy.set !== "afoot" || way !== (trail.way * lies.side > 0 ? 1 : -1)
            || Math.abs((drawnAt.y - doing.place.y) / lies.pixel - up) >= Letters.SQUARE)
            return false;
        if ((her - puppyAt - Letters.SQUARE / 2) * way <= 0)
            return true;
        return way > 0 ? next.puppy.x + Letters.SQUARE > her - Mail.OVER : inward;
    }

    // Whether she has changed her mind as the puppy runs after her, its
    // `next` drawing on her ground: bound for another seat than the one
    // the ledge is drawn at, or for none it can run to and not sat there.
    // Three frames of it, since her seat and her doing are told apart, and
    // its run is cut short where it is (Follows.stops), so it never runs
    // on past her to a seat she left for another.
    function strays(next: var): bool {
        const one = doing.bound ?? null;
        const runs = next.beat === "follows" && !next.done && drawnAt !== null
            && (next.puppy.lifted ?? 0) === 0;
        const off = runs && !blink.running && !Letters.there(drawnAt, one ?? home);
        strayed = off ? strayed + 1 : 0;
        return strayed > 2;
    }

    // Lays the ledge where she sits and sets the puppy about what's wanted,
    // from how it stands (Letters.lays, Posts.shows); at once under the
    // launcher's card. With the puppy about already, it's let get to its
    // next rest first, never stopped mid-gesture; under the card, or with
    // the ground gone from under it, it's taken as having got where it
    // was going. As the ground slides under it nothing is settled, and
    // the slide done it's settled from what she's `read` as doing
    // (slides()).
    function settle(read: var): void {
        if (rode.on || (blink.running && !read && Letters.unsettled(home, doing)))
            return;
        const now = Letters.reads(read ?? Object.assign({ home }, doing), laidAt, drawnAt);
        trail = Letters.trails(trail, now);
        const lay = Letters.lays({ laid: laidAt, drawn: drawnAt, up }, now);
        if (JSON.stringify(lay.laid) !== JSON.stringify(laidAt)) {
            // Sat at a seat that's new, she came to it from behind her.
            // Leaving one, her way is counted from there, so a wander
            // before it isn't taken for the way she went.
            if (lay.laid !== null)
                came = now.carried ? came : -trail.way;
            else
                trail = { x: trail.x, way: 0 };
            laidAt = lay.laid;
        }
        // Her seat only moved along the top the puppy stands on: it waits
        // there with its bag on, the ledge is drawn at her new seat once
        // she sits and it stands there packed, with no step of its own,
        // and it walks to her along the top (Comes.follows).
        // Stood on another top than hers, where her way climbed, it has
        // no way along hers: only a hop to it, or the air.
        const apart = stands.puppy?.set === "laden" && (stands.puppy.lifted ?? 0) !== 0;
        const onward = up && !lay.here && !apart
            ? Letters.onward(lies, laidOn(Letters.bound(now)),
            packed ? stands.puppy : stands.puppy && { x: Mail.OVER, faces: -1 }) : null;
        const set = Letters.draws(lay, onward !== null && packed);
        // She moves between workspaces and is whole on her new top: gone
        // with the pile, the puppy comes in behind her, the ledge drawn
        // at her seat to be on the side she came from, and trails her.
        const said = !set.here && (now.moving || tailed !== "") ? bound(now, lay.laid) : null;
        const tails = said !== null && (tailed !== "" ? tailed === [said.x, said.y].join()
            : stands.puppy === null && showing === null && stands.seen > 0 && asked > 0);
        const behind = tails ? Comes.heads(Object.assign(laidOn({ x: said.x, y: said.y }),
            { column: said.column }), now.place, tailed === "" ? 0 : side) : null;
        if (behind !== null && tailed === "") {
            drawnOn = said.column;
            stood(Object.assign(Mail.copied(stands), { side: behind.side }));
        }
        tailed = behind === null ? "" : [said.x, said.y].join();
        const drawn = behind === null ? set.drawn : { x: said.x, y: said.y };
        if (JSON.stringify(drawn) !== JSON.stringify(drawnAt))
            drawnAt = drawn;
        if (set.here && JSON.stringify(column) !== JSON.stringify(drawnOn))
            drawnOn = column;
        if (set.walks)
            stood(Mail.relaid(stands, onward.side, onward.puppy));
        // She's off for another window all along level tops: it packs
        // and stands, and then the ledge is drawn at her seat to be, the
        // puppy counted from there with no step of its own, and it runs
        // after her in sight, over the gaps she jumped (Follows.runs;
        // Joel, 2026-12-16: "the puppy, when moving across windows, needs
        // to jump like the kitty instead of disappearing and reappearing").
        const next = up && !set.here && onward === null ? bound(now, lay.laid) : null;
        // She turned back to a seat on the top it waited on, which it
        // stood on another top to reach: the ledge is drawn there, the
        // puppy counted from it with no step, and it runs to her along
        // that one top as along any (Hops.back).
        const turned = next !== null && apart && packed ? Hops.back(lies,
            Object.assign(laidOn({ x: next.x, y: next.y }), { column: next.column }),
            stands.puppy) : null;
        if (turned !== null) {
            backed = [next.x, next.y].join();
            perch = null;
            leapt = null;
            drawnAt = { x: next.x, y: next.y };
            drawnOn = next.column;
            stood(Waits.relaid(stands, turned.side, turned.puppy));
            later();
            return;
        }
        if (backed !== "" && (next === null || backed !== [next.x, next.y].join()))
            backed = "";
        const tops = next === null ? null : next.tops ?? (backed === "" ? null : [next.column]);
        const heads = tops && !apart ? Follows.heads(lies,
            Object.assign(laidOn({ x: next.x, y: next.y }), { column: next.column }),
            packed ? stands.puppy : stands.puppy && { x: Mail.OVER, faces: -1 }, tops)
            : null;
        if (heads !== null && packed && drawnAt !== null && !Letters.there(drawnAt, next)) {
            drawnAt = { x: next.x, y: next.y };
            drawnOn = next.column;
            stood(Mail.relaid(stands, heads.side, heads.puppy));
        }
        // Her way climbs: it packs and waits in sight on its own top, the
        // ledge drawn at her seat to be and the puppy counted from there,
        // lifted as far as its top is over hers; and once she's whole on
        // her new top it goes after her from top to top (Hops.heads,
        // Leaps.goes), never off the screen and in again.
        const bent = up && onward === null && heads === null && behind === null
            ? bound(now, lay.laid) : null;
        // Its way is found from where it stands with its bag on; afoot
        // on that way, or come to her top before she has sat, the way
        // found last stands, so nothing sets it off anew.
        const there = bent !== null && drawnAt !== null && Letters.there(drawnAt, bent);
        const finds = Boolean(bent?.tiles) && !bent.tops
            && (!there || stands.puppy?.set === "laden");
        const found = finds ? Hops.heads(lies,
            Object.assign(laidOn({ x: bent.x, y: bent.y }), { column: bent.column }),
            stands.puppy?.set === "laden" ? stands.puppy
                : stands.puppy && { x: Mail.OVER, faces: -1 },
            { tiles: bent.tiles, perch: perch ?? drawnOn }) : null;
        const hops = found ?? (there && leapt?.to === [bent.x, bent.y].join()
            && !(set.here && finds) ? leapt.hops : null);
        leapt = hops === null ? null : { to: [bent.x, bent.y].join(), hops };
        if (hops !== null && packed && drawnAt !== null && !Letters.there(drawnAt, bent)) {
            perch = perch ?? drawnOn;
            drawnAt = { x: bent.x, y: bent.y };
            drawnOn = bent.column;
            stood(Waits.raised(Waits.relaid(stands, hops.side, hops.puppy), hops.puppy.lifted));
        } else if (hops === null && set.here && perch !== null) {
            perch = null;
        }
        const to = behind !== null ? said : hops === null ? next : bent;
        const lands = hops !== null && (set.here || Waits.landed(now.place, bent, wide));
        const along = behind !== null ? `${tailed} trails` : heads === null && hops === null ? null
            : drawnAt === null || !Letters.there(drawnAt, to) ? "sets"
            : [to.x, to.y].join() + (hops === null || lands ? "" : " waits");
        const chase = along === null || along === "sets" ? null : Object.assign({
            her: now.place ? ahead(now.place) : 0, pace: Trots.hers(lies.pixel),
            left: now.bound ? to.left - (Date.now() - heard.at) : 0
        }, behind !== null ? { trails: true, side: behind.side, gaps: [],
            waited: waited && lies.ends >= Letters.REACH }
            : hops === null ? { gaps: heads.gaps }
            : { legs: hops.legs, waits: !lands, faces: trail.way * lies.side > 0 ? 1 : -1 });
        wentBy = set.here || !up || onward !== null || heads !== null || hops !== null ? null
            : Letters.went(wentBy, lies, now, { wide, way: trail.way });
        // The puppy at play with her comes with the mail once its visit ends.
        if (visited && stands.puppy === null)
            return;
        // She's off for another window, or sat by now at a seat that isn't
        // along its top: the puppy goes after her at once (Posts.leaves).
        const off = now.departing || (lay.laid !== null && onward === null);
        const wanted = Letters.wants(up, { here: set.here && hops === null && !apart, waited,
            stands: Letters.grounded(now) || behind !== null,
            left: wentBy, came, off, along }, { held: lies, free });
        const wants = JSON.stringify(wanted);
        if (wants === wantedFor) {
            if (set.here)
                heeds(now);
            else if (hops !== null && !lands)
                gazes(now);
            return;
        }
        const fetches = !(carded || wanted.gone) && Posts.fetches(stands, wanted);
        if (showing === null && fetches && Date.now() < fetchedAt + fetchEvery) {
            fetch.interval = fetchedAt + fetchEvery - Date.now();
            fetch.restart();
            return;
        }
        // Turned after her, it turns back to the pile first, and what's
        // wanted is planned from there once it has.
        if (showing === null && stands.puppy?.minds && !(carded || wanted.gone)) {
            shows(Rests.turns(stands, "", paced()));
            return;
        }
        if (showing !== null && !(carded || wanted.gone)) {
            showing = Posts.cut(showing, played());
            wantedFor = "";
            return;
        }
        wantedFor = wants;
        if (fetches)
            fetchedAt = Date.now();
        // Not there yet as she sits, with new mail or gone with a
        // workspace, it comes as a first time: told its way in along
        // the tops where her own top's end is out in the screen (Joel,
        // 2026-12-16 19:24Z: "the puppy is not racing across the screen,
        // he jumps up and down from the top"). Gone by the air it drops.
        const fresh = chase === null && set.here && stands.puppy === null
            && (stands.seen === 0 || slidOff);
        const enters = fresh ? Comes.enters(lies, laidOn(drawnAt), now.tiles) : null;
        const plan = Posts.shows(showing?.done ?? stands, wanted,
            Object.assign(paced(), { chase: fresh ? { enters, fresh } : chase }));
        if (plan.steps.length === 0 || carded || wanted.gone) {
            clock.stop();
            showing = null;
            stood(Object.assign({ beat: "" }, plan.done));
            later();
            return;
        }
        shows(plan);
    }

    // How far into its showing the puppy is, in ms.
    function played(): real {
        return since + (clock.running ? clock.elapsedTime * 1000 : 0);
    }

    // Sets the puppy about a showing from its first drawing.
    function shows(next: var): void {
        showing = next;
        since = 0;
        clock.restart();
    }

    // The ground beginning to slide under the row, or done sliding
    // (Letters.rides; Joel, 2026-12-16: "same with the dog & mail &etc").
    // Sliding, the row is held as it lay, the puppy in the drawing it was
    // on, and her screen draws it off with the workspace. Done, it's
    // settled in the turn that says so, never a turn later, when it would
    // be drawn once where it lay with nothing sliding it: gone, where she
    // moved, or going on from that drawing.
    function slides(): void {
        const was = rode;
        const now = Letters.rides(was, doing);
        if (now.on === was.on && now.moved === was.moved)
            return;
        rode = now;
        if (now.on === was.on)
            return;
        if (now.on) {
            since = played();
            clock.stop();
            return;
        }
        settle(Letters.slid(was, Object.assign({ home }, doing)));
        slidOff = was.moved && stands.puppy === null && stands.seen > 0;
        if (showing !== null)
            clock.restart();
    }

    // Each change read once the turn that made it is done, so a letter
    // and the word that somebody waits on it, said together, are one want.
    function later(): void {
        Qt.callLater(ledge.settle);
    }

    // Her report says how many the margin asks for, so it's said again as
    // that changes though nothing drawn does: a ledge already bare, for her
    // being off her seat, has nothing to take away for the last one read.
    onAskedChanged: {
        later();
        changed();
    }
    onWaitedChanged: later()
    onVisitedChanged: later()
    onHomeChanged: {
        blink.running = Letters.unsettled(home, doing);
        later();
    }
    onDoingChanged: {
        slides();
        later();
    }
    onLiesChanged: later()
    onCardedChanged: {
        if (!carded || showing === null)
            return;
        clock.stop();
        stood(Object.assign({ beat: "" }, showing.done));
        showing = null;
        wantedFor = "";
        later();
    }
    Component.onCompleted: {
        slides();
        later();
    }

    FrameAnimation {
        id: clock

        onTriggered: {
            // Read half a frame in, so a frame that comes a hair early
            // or late shows the drawing it falls in: read on the frame's
            // edge, which is each drawing's edge too, a hold of four
            // frames would show as three on one pass and five the next.
            const now = Posts.frame(ledge.showing, ledge.played() + Trots.TICK / 2);
            if (ledge.strays(now)) {
                ledge.shows(Follows.stops(now, ledge.paced()));
                return;
            }
            if (ledge.crowds(now)) {
                ledge.since -= frameTime * 1000;
                return;
            }
            ledge.stood(now);
            if (now.done) {
                clock.stop();
                ledge.showing = null;
                // At rest, it may be about what's wanted now.
                ledge.later();
            }
        }
    }

    Timer {
        id: fetch

        onTriggered: ledge.later()
    }

    // How long her seat may be unsettled, nothing settled (Letters.unsettled).
    Timer {
        id: blink

        interval: Letters.BLINKS
        onTriggered: ledge.later()
    }

    // Sat with nothing to do, it's never still for long: a rest, then an
    // idle, at the theme's pace, and none under the launcher's card,
    // while it's at play with her, while the ground slides under it, or
    // while nobody's there to see one.
    Timer {
        interval: Rests.rests(Math.random(), Theme.motion.slowdown)
        repeat: true
        running: ledge.pose !== "" && ledge.showing === null && !ledge.carded && !ledge.visited
            && !ledge.unwatched && !ledge.rode.on
        onTriggered: {
            const idle = Posts.idles(ledge.stands, Math.random(), Object.assign(ledge.paced(),
                { calm: ledge.calm, since: Date.now() - ledge.largeAt }));
            ledge.calm = idle !== null && Rests.large(idle);
            if (ledge.calm)
                ledge.largeAt = Date.now() + idle.ends;
            interval = Rests.rests(Math.random(), Theme.motion.slowdown,
                idle?.done ?? ledge.stands, ledge.calm);
            if (idle === null)
                return;
            ledge.shows(idle);
        }
    }

    // Where `at` logical pixels falls on one of the screen's own.
    function snapped(at: real): real {
        return Math.round(at * ratio) / ratio;
    }

    // Where a drawing is put that begins `out` of her pixels from her
    // middle, within the stretch that's drawn.
    function put(out: real): real {
        return ledge.lies ? ledge.snapped(Letters.put(ledge.lies, out) - ledge.within.from) : 0;
    }

    // Where the puppy's drawing, or the letter in its jaws, is put that
    // begins `out` of her pixels from her middle, within its own stretch.
    function reached(out: real): real {
        return ledge.lies ? ledge.snapped(Letters.put(ledge.lies, out) - ledge.reach.from) : 0;
    }

    // The letters and the bag, drawn no further than her top goes.
    Item {
        x: ledge.snapped(ledge.within.from)
        y: ledge.lies ? ledge.snapped(ledge.lies.y) : 0
        width: ledge.snapped(ledge.within.to) - x
        height: ledge.wide
        clip: true
        visible: ledge.lies !== null

        // The pile, the top letter over those under it, and only on her
        // side of the bag's lip.
        Item {
            readonly property real from: Math.min(ledge.lies?.middle ?? 0, ledge.lip)

            x: ledge.snapped(from - ledge.within.from)
            width: ledge.snapped(Math.abs(ledge.lip - (ledge.lies?.middle ?? 0)))
            height: parent.height
            clip: true

            Repeater {
                model: Letters.MOST

                Drawn {
                    required property int index
                    readonly property bool lain: index < ledge.lie.length

                    x: lain ? ledge.put(ledge.lie[index]) - parent.x : 0
                    z: Letters.MOST - index
                    rows: lain ? Theme.pixels.letter : []
                    tones: Theme.made
                }
            }
        }

        // The bag, its mouth to her: over the pile, so a letter under its
        // lip is hidden, and behind the puppy and the letter in its jaws,
        // since it came down the puppy's far side and lies there (Joel,
        // 2026-12-16: "the mailbag is smaller than the letters"; the
        // bigger one would hide the puppy that stood behind it).
        Drawn {
            x: ledge.put(ledge.bagAt)
            z: 0
            rows: ledge.bagAt < 0 ? []
                : MarginCat.turned(Theme.pixels[Mail.DRAWN.bag] ?? [], -ledge.side)
            tones: Theme.tone
        }
    }

    // The puppy and the letter in its jaws, over the bag and the pile:
    // within her top too, but for its way in and out, when it's drawn
    // from the screen's top down to her ground, and on to the screen's
    // edge past the end it bounds over, so it comes from off the screen
    // and never out of bare desktop at her window's corner (Joel,
    // 2026-12-15: "i hate how he just appears when the kitty picks a
    // spot").
    Item {
        id: his

        readonly property real ground: ledge.lies ? ledge.snapped(ledge.lies.y) : 0

        x: ledge.snapped(ledge.reach.from)
        width: ledge.snapped(ledge.reach.to) - x
        // Down to her ground, and on down to the puppy's own where it
        // stands on a top under hers, her way having climbed.
        height: ground + ledge.wide + Math.max(0, -ledge.lifted) * ledge.pixel
        clip: true
        visible: ledge.lies !== null

        // The letter in the puppy's jaws, over the puppy as the script
        // says, so all its ink shows and it's the size of the laid ones
        // (Joel, 2026-12-16 16:33Z: "he holds a letter smaller than the
        // ones that are put down"; its end lay hidden behind his chest).
        Drawn {
            x: ledge.held ? ledge.reached(ledge.held.x) : 0
            y: his.ground + (ledge.held ? ledge.held.y * ledge.pixel : 0)
            z: ledge.held?.over ? 4 : 1
            rows: ledge.held ? Theme.pixels.letter : []
            tones: Theme.made
        }

        Drawn {
            x: ledge.reached(ledge.puppyAt)
            y: his.ground - ledge.lifted * ledge.pixel
            z: 2
            rows: MarginCat.turned(Theme.pixels[ledge.pose] ?? [], ledge.faces * ledge.side)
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

        width: ledge.wide
        height: ledge.wide

        Repeater {
            model: Pixels.toned(drawn.rows)

            Rectangle {
                required property var modelData

                x: modelData.x * ledge.pixel
                y: modelData.y * ledge.pixel
                width: modelData.across * ledge.pixel
                height: ledge.pixel
                antialiasing: false
                color: drawn.tones[modelData.tone] ?? Theme.text
            }
        }
    }
}
