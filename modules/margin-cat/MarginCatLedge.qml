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
// Long because every rule file's answer meets here in the one settle(),
// which reads her screen once a turn and keeps what the ledge knows of
// where it lies; split, each half would read and write the other's state.
pragma ComponentBehavior: Bound
import qs
import QtQuick
import KeyTimes
import Heap
import "MarginCatProbe.js" as Probe
import "MarginCat.js" as MarginCat
import "MarginCatComes.js" as Comes
import "MarginCatFollows.js" as Follows
import "MarginCatGrounds.js" as Grounds
import "MarginCatHops.js" as Hops
import "MarginCatLeaps.js" as Leaps
import "MarginCatLetters.js" as Letters
import "MarginCatMail.js" as Mail
import "MarginCatPosts.js" as Posts
import "MarginCatRests.js" as Rests
import "MarginCatTrots.js" as Trots
import "MarginCatWaits.js" as Waits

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
    // Whether the tile it's drawn on is no longer hers, so her screen is
    // asked for every tile (`scouts`), and the row's fall while its
    // ground is gone (Grounds.falls), with how the ledge stood then;
    // and, where she was borne by her window the turn before (rides()),
    // the lead the row had of her as that ride began (Grounds.borne).
    property bool astray: false
    property var fall: null
    property var bore: null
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
    // A plan cut short, as Rests.slices keeps it from turn to turn, and how
    // many turns plans were cut short at in all, which the view's case reads.
    property var plans: null
    property int cutShort: 0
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
    // Whether it seeks its way in or out over other tops than hers
    // (Comes.seeks), and so her screen is to hear every tile of the glass
    // (MarginCat.travels): from the turn it means to come or go until
    // that's under way or SCOUTS has passed, and through its going. Never
    // as it sits or lies, and never by what the tiles say, which would
    // have the two ask each other in a ring.
    property bool sought: false
    readonly property bool scouts: astray || (sought && (scout.running || showing !== null))
    // The tile of the window her seat is counted from, with its id (her
    // screen's Tiles.of), and what the strip's last scroll under a puppy
    // afoot left (strip()): that tile as last heard, when it scrolled,
    // her seat to be as named then, and how far aside the ledge was drawn,
    // `aside` closing from there on niri's spring.
    property var sat: null
    property var strode: ({ sat: null, at: 0, bound: "", from: 0 })
    property real aside: 0
    readonly property var spring: Object.assign({}, Theme.motion.spring,
        { slowdown: Theme.motion.slowdown })
    readonly property real slideMs: MarginCat.slides(spring)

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
    // her top, and on to the screen's edge past the end it bounds over;
    // the whole screen while it's off her ground, on a top of its own,
    // in the air or whole past her top's end, so nothing hides it (a
    // real niri, 2026-12-18: waiting on the next column's top to go
    // round, it was cut away at her top's end, gone five seconds).
    readonly property real stoodAt: lies ? Letters.put(lies, puppyAt) : 0
    readonly property bool afield: perch !== null || lifted !== 0
        || (lies !== null && (stoodAt >= within.to || stoodAt + wide <= within.from))
    readonly property var reach: ({
        from: past * side < 0 || afield ? 0 : within.from,
        to: past * side > 0 || afield ? across : within.to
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

    // The ground under a row that's up, as she does `now` (Grounds.reads):
    // another top under it at its level is its own; held to while she
    // sits with no seat said; and with none under it, it goes down as one
    // piece, nothing packed in the air and nothing gone (Grounds.falls),
    // lands, and is settled from there. Whether this turn settles no more.
    function grounds(now: var, held: bool): bool {
        const based = up && tailed === "" && !rode.on && lies !== null
            && !(now.riding || now.carried || now.moving || now.sliding);
        // Afoot on the ledge's level it's on her top, whatever ground it
        // came round from; waiting apart on one of its own, it isn't.
        const afoot = based && fall === null && Grounds.afoot(stands);
        const rooted = based && (perch === null || afoot);
        if (rooted && fall !== null && now.sitting && Letters.there(home, drawnAt)) {
            stood(fall.stood);
            [fall, drawnOn] = [null, column];
        }
        const spans = rooted
            ? Grounds.taken(lies, afoot ? null : drawnAt, wide, stands.puppy) : null;
        const read = Grounds.reads({ on: rooted ? drawnOn : null, seated: home !== null, across,
            afoot, spans,
            level: home !== null && drawnAt !== null && Math.abs(home.y - drawnAt.y) < 0.5
        }, now, column);
        if (held && !(read.falls || fall !== null))
            return true;
        if (read.asks && !astray)
            scout.restart();
        astray = read.asks;
        if (rooted && read.on !== drawnOn)
            drawnOn = read.on;
        // Held with no clock as she's there unsaid, the tiles to hear
        // yet: a slow niri is no reason to take the pile away.
        const unsat = home === null && Grounds.stays(now);
        if (!(read.falls || fall !== null))
            return read.holds || (read.waits && (unsat || scout.running));
        // A puppy afoot comes down on what's under it, and by itself.
        const alone = fall?.alone ?? afoot;
        const to = !now.heard && fall !== null ? fall.to : Grounds.lands(now.tiles,
            alone ? fall?.spans ?? spans : { from: drawnAt.x, to: drawnAt.x + wide },
            drawnOn.top, Grounds.floor(across, height));
        const beside = !alone && now.place && !(now.moving || now.sliding || now.held)
            && Math.abs(now.place.x - drawnAt.x) < 0.5;
        const was = fall?.stood ?? Grounds.halted(stands);
        if (alone)
            perch = null;
        if (fall === null && showing !== null) {
            clock.stop();
            [showing, wantedFor] = [null, ""];
        }
        const next = Grounds.falls(fall, { y: drawnAt.y, to: to.top - wide, cell: pixel,
            her: beside ? now.place.y : null, tall: wide, clock: Date.now() });
        drawnAt = { x: drawnAt.x, y: next.y };
        laidAt = laidAt && drawnAt;
        fall = next.landed ? null : Object.assign(next.fall,
            { stood: was, to, alone, spans: fall?.spans ?? spans });
        if (!next.landed) {
            stood(Grounds.aloft(was, to.top - wide - next.y));
            return true;
        }
        [drawnOn, wantedFor] = [to, ""];
        if (was.puppy === null)
            stood(was);
        else
            shows(Grounds.thuds(was, paced()));
        return true;
    }

    // Her own window moves with her on it: the row goes where it goes,
    // drawn as far from her as it lay for as long as she's borne, at
    // her place where she rode from her seat (Grounds.borne), on
    // her window's tile from then; what the puppy was about plays on,
    // and nothing is settled until her ride is done. Whether it is so:
    // set down, the row is set down with her, to the pixel, and for good
    // only as the ledge `settles`, since her screen's word changes more
    // than once in the turn she is (a real niri, 2026-12-18: borne no
    // longer a word before her last place, the row was left nine tenths
    // of a pixel short, taken for one not at her seat and packed).
    function rides(settles: bool): bool {
        const hers = up && lies !== null && tailed === "" && fall === null
            && (perch === null || Grounds.afoot(stands));
        const to = Grounds.borne(doing, hers, bore, drawnAt);
        bore = to !== null && (doing.borne === true || !settles) ? { lead: to.lead } : null;
        if (to === null)
            return false;
        if (to.x !== drawnAt.x)
            bears(to.x - drawnAt.x);
        if (to.y !== drawnAt.y)
            drawnAt = { x: drawnAt.x, y: to.y };
        [laidAt, drawnOn, perch] = [laidAt && drawnAt, column, null];
        return doing.borne === true;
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

    // Whether the puppy's next drawing, `next` (Posts.frame), would crowd
    // her as it runs after her to the seat the ledge is drawn at: it's
    // held in the drawing it's in until she's on (Waits.crowds).
    function crowds(next: var): bool {
        const one = doing.bound ?? null;
        if (next.beat === "follows" && stale())
            return true;
        return next.beat === "follows" && one !== null && Boolean(doing.place) && lies !== null
            && drawnAt !== null && Letters.there(drawnAt, one) && Waits.crowds(next.puppy, {
                her: ahead(doing.place), puppy: puppyAt, way: trail.way * lies.side > 0 ? 1 : -1,
                free: perch === null || Waits.landed(doing.place, one, wide),
                over: (drawnAt.y - doing.place.y) / lies.pixel });
    }

    // Whether she has changed her mind as the puppy runs after her, its
    // `next` drawing on her ground: bound for another seat than the one
    // the ledge is drawn at, or for none it can run to and not sat there.
    // Three frames of it, since her seat and her doing are told apart, and
    // its run is cut short where it is (Follows.stops), so it never runs
    // on past her to a seat she left for another. Sat where the ledge is
    // drawn with her seat unsaid, as niri lays her window out anew, she
    // has changed nothing, and its run plays on.
    function strays(next: var): bool {
        const one = doing.bound ?? null;
        const runs = next.beat === "follows" && !next.done && drawnAt !== null
            && (next.puppy.lifted ?? 0) === 0 && !doing.borne;
        const unsaid = home === null && one === null && Boolean(doing.sitting && doing.place)
            && Letters.there(drawnAt, doing.place);
        const off = runs && !blink.running && !unseen(true) && !unsaid
            && !Letters.there(drawnAt, one ?? home);
        strayed = off ? strayed + 1 : 0;
        return strayed > 2;
    }

    // niri scrolled the strip under a puppy afoot, or a row she's not sat
    // by: all the ledge keeps of the screen goes over with the tops
    // (bears()), and it's drawn a lag short of there on niri's spring, by
    // her screen where she rides. Sat by her row, she carries it herself
    // (Letters.reads). Nothing is settled until her screen says her way
    // anew, or the blink is out, so a seat to be said before the scroll
    // cuts no run.
    function strip(): void {
        const by = Waits.scrolled(strode.sat, sat);
        const hers = Boolean(doing.sitting) && laidAt !== null && Letters.there(laidAt, drawnAt);
        const moved = by !== 0 && up && !rode.on && !hers;
        strode = !moved ? Object.assign({}, strode, { sat }) : { sat, at: Date.now(),
            bound: Waits.named(doing.bound), from: doing.riding ? 0 : aside - by };
        if (!moved)
            return;
        bears(by);
        aside = strode.from;
        blink.restart();
    }

    // Whether her way is as it was said before the strip's last scroll
    // yet, a report or two: the puppy is held in its drawing meanwhile.
    function stale(): bool {
        return strode.bound !== "" && Date.now() - strode.at < Letters.BLINKS
            && Waits.named(doing.bound) === strode.bound;
    }

    // All it keeps of the screen, `by` further across (Waits.shifted).
    function bears(by: real): void {
        const to = Waits.shifted({ drawnAt, drawnOn, laidAt, perch, heard, leapt, backed, tailed,
            wantedFor }, by);
        Object.keys(to).forEach(key => {
            ledge[key] = to[key];
        });
    }

    // Whether the puppy is off the glass, at all (`part`) or wholly, as a
    // scroll of the strip may take the top it's on.
    function unseen(part: bool): bool {
        return lies !== null && stands.puppy !== null
            && Waits.unseen(Letters.put(lies, puppyAt) + aside, { wide, across, part });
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
        const [t0, m0, s0] = [KeyTimes.now(), Heap.standing().madeInAll, Trots.spent()];
        try {
            settled(read);
        } finally {
            Probe.add("settle ways", Trots.spent() - s0, 0);
            Probe.add("ledge settle", KeyTimes.now() - t0, Heap.standing().madeInAll - m0);
        }
    }
    function settled(read: var): void {
        if (rode.on || (!read && rides(true)))
            return;
        const [hid, now] = [unseen(false), Grounds.arrives(Grounds.leaves(
            Letters.reads(read ?? Object.assign({ home }, doing), laidAt, drawnAt),
            up ? drawnAt : null, column, heard.bound), up && perch === null ? drawnAt : null)];
        // The row's fall waits on no blink: she falls at once as a row
        // closes under her, and the row is one piece with her.
        const held = !read && (stale() || (blink.running && Letters.unsettled(home, doing))
            || (up && Grounds.lingers(home, laidAt, doing)));
        if ((!read && grounds(now, held)) || held)
            return;
        // Caught as she walked off, she rides the scroll that caught her,
        // the row hers no longer: what the puppy was about plays on where
        // the ledge went over with the strip, off the glass with it where
        // that goes, and it's settled as her ride ends.
        if (!read && now.riding && up)
            return;
        // Carrying her row herself as she rides, all else goes with it.
        if (now.carried && Math.abs(now.place.x - drawnAt.x) >= 0.5)
            bears(now.place.x - drawnAt.x);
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
        const tails = said !== null && (tailed !== "" ? tailed === Waits.named(said)
            : stands.puppy === null && showing === null && stands.seen > 0 && asked > 0);
        const behind = tails ? Comes.heads(Object.assign(laidOn({ x: said.x, y: said.y }),
            { column: said.column }), now.place, tailed === "" ? 0 : side) : null;
        if (behind !== null && tailed === "") {
            drawnOn = said.column;
            stood(Object.assign(Mail.copied(stands), { side: behind.side }));
        }
        tailed = behind === null ? "" : Waits.named(said);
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
            backed = Waits.named(next);
            perch = null;
            leapt = null;
            drawnAt = { x: next.x, y: next.y };
            drawnOn = next.column;
            stood(Waits.relaid(stands, turned.side, turned.puppy));
            later();
            return;
        }
        if (backed !== "" && (next === null || backed !== Waits.named(next)))
            backed = "";
        // The top it stands on is ground to run from too (Waits.grounds).
        const hers = next === null ? null : next.tops ?? (backed === "" ? null : [next.column]);
        const tops = next === null || now.moving || perch !== null ? hers
            : Waits.grounds(hers, drawnOn, next, pixel);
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
        const found = finds ? Comes.climbs(lies,
            Object.assign(laidOn({ x: bent.x, y: bent.y }), { column: bent.column }),
            stands.puppy?.set === "laden" ? stands.puppy
                : stands.puppy && { x: Mail.OVER, faces: -1 },
            { tiles: bent.tiles, perch: perch ?? drawnOn,
                floor: Grounds.floor(across, height) }) : null;
        const hops = found ?? (there && leapt?.to === Waits.named(bent)
            && !(set.here && finds) ? leapt.hops : null);
        leapt = hops === null ? null : { to: Waits.named(bent), hops };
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
            : Waits.named(to) + (hops === null || lands ? ""
                : hops.legs[0].falls ? " waits to drop" : " waits");
        const chase = along === null || along === "sets" ? null : Object.assign({
            her: now.place ? ahead(now.place) : 0, pace: Trots.hers(lies.pixel),
            left: now.bound ? to.left - (Date.now() - heard.at) : 0
        }, behind !== null ? { trails: true, side: behind.side, gaps: [],
            waited: waited && lies.ends >= Letters.REACH }
            : hops === null ? { gaps: heads.gaps }
            : { legs: hops.legs, waits: !lands, faces: trail.way * lies.side > 0 ? 1 : -1,
                over: now.place ? (drawnAt.y - now.place.y) / lies.pixel : undefined });
        wentBy = set.here || !up || onward !== null || heads !== null || hops !== null ? null
            : Letters.went(wentBy, lies, now, { wide, way: trail.way });
        // The puppy at play with her comes with the mail once its visit ends.
        if (visited && stands.puppy === null)
            return;
        // She's off for another window, or sat by now at a seat that isn't
        // along its top: the puppy goes after her at once (Posts.leaves).
        const off = now.departing || (lay.laid !== null && onward === null);
        // Off for a seat that's said, the seat she left may be nowhere, its
        // window scrolled off the glass: the ground it's drawn on stands.
        // With nothing on it, it's laid on the side a way in reaches the
        // screen's edge by (Comes.sided), and as ever where none does.
        const rows = { "1": laid(1), "-1": laid(-1) };
        const here = set.here && hops === null && !apart;
        // Its way sought over other tops than hers is planned once her
        // screen has said them (`heard`), or SCOUTS on, as it was before.
        const seeks = here && !carded && (up ? asked === 0 && stands.puppy !== null : asked > 0)
            && Comes.seeks(rows, up ? lies : null);
        if (seeks && !sought)
            scout.restart();
        sought = seeks;
        if (seeks && scout.running && !now.heard)
            return;
        const pick = up || !set.here || asked === 0 ? 0
            : Comes.sided(rows, laidOn(drawnAt), now.tiles);
        const row = up ? lies : pick === 0 ? free : laid(pick);
        const wanted = Letters.wants(up, { here, waited,
            stands: Letters.grounded(now) || behind !== null
                || (Boolean(now.departing) && to !== null),
            left: wentBy, came, off, along }, { held: lies, free: row });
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
        // Running after her off the glass, where a scroll took its top,
        // its run stands until it's whole in sight (the clock).
        if (showing !== null && beat === "follows" && unseen(true) && !(carded || wanted.gone))
            return;
        if (showing !== null && !(carded || wanted.gone)) {
            showing = Posts.cut(showing, played());
            wantedFor = "";
            return;
        }
        // At rest wholly off the glass with no way to her in sight, it's
        // gone unseen, and comes in along the tops (Comes.enters), by no drop.
        if (packed && along === null && !set.here && unseen(false) && !carded) {
            stood(Mail.bare());
            slidOff = true;
            later();
            return;
        }
        // Not there yet as she sits, with new mail or gone with a
        // workspace, it comes as a first time: told its way in along
        // the tops where her own top's end is out in the screen (Joel,
        // 2026-12-16 19:24Z: "the puppy is not racing across the screen,
        // he jumps up and down from the top"). Gone by the air it drops.
        const fresh = chase === null && set.here && stands.puppy === null
            && (stands.seen === 0 || slidOff);
        const enters = fresh ? Comes.enters(row, laidOn(drawnAt), now.tiles) : null;
        // With nothing left for him it goes out along the tops where its
        // own doesn't reach the screen's edge (Comes.exits).
        const quits = wanted.laid && wanted.count === 0 && stands.puppy !== null
            ? { exits: Comes.exits(lies, laidOn(drawnAt), now.tiles) } : chase;
        // Planned a turn's room at a time (Rests.slices), so no plan holds the thread
        // that hears Joel's keys a frame: cut short, it's made on next frame (`slice`).
        const sliced = Rests.slices(plans, wants, fresh ? { enters, fresh } : quits, Date.now());
        let plan = null;
        const [p0, q0, s0] = [KeyTimes.now(), Heap.standing().madeInAll, Trots.spent()];
        const planned = late => console.warn("PLAN " + JSON.stringify({
            at: Math.round(p0), ms: Math.round((KeyTimes.now() - p0) * 10) / 10,
            mb: Math.round((Heap.standing().madeInAll - q0) * 1000) / 1000, late,
            ways: Trots.spent() - s0,
            cuts: sliced.cuts, steps: plan?.steps.length ?? -1, wants: wants.slice(0, 200) }));
        try {
            plan = Posts.shows(showing?.done ?? stands, wanted, Object.assign(paced(), row
                ? { ends: row.ends, back: row.back, closed: row.closed, screen: row.screen } : {},
                { chase: sliced.chase, plans: sliced.memo }));
        } catch (late) {
            if (late !== Rests.LATER)
                throw late;
            planned(true);
            plans = sliced;
            slice.restart();
            return;
        }
        planned(false);
        plans = null;
        cutShort += sliced.cuts;
        wantedFor = wants;
        if (fetches)
            fetchedAt = Date.now();
        if (plan.steps.length === 0 || carded || wanted.gone) {
            clock.stop();
            showing = null;
            stood(Object.assign({ beat: "" }, plan.done));
            // Gone wholly off the glass, where a scroll took its top with it
            // on, nobody saw it go: it comes as a first time, by no drop.
            slidOff = slidOff || (hid && stands.puppy === null);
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
    onSatChanged: strip()
    onHomeChanged: {
        if (Letters.unsettled(home, doing))
            blink.restart();
        later();
    }
    // Borne with her it goes in this very turn, never a frame behind.
    onDoingChanged: {
        const [t0, m0] = [KeyTimes.now(), Heap.standing().madeInAll];
        slides();
        if (rode.on || !rides(false))
            later();
        Probe.add("ledge doing", KeyTimes.now() - t0, Heap.standing().madeInAll - m0);
    }
    // SCRATCH, never merged: the thread's held turns of 8 ms or more, what the heap made
    // and the collector spent, and each named piece's sum, said twice a second.
    Timer {
        id: probe

        property real from: KeyTimes.now()
        property real made: Heap.standing().madeInAll
        property real spent: Heap.collected()
        property real ran: KeyTimes.ran()

        interval: 500
        repeat: true
        running: true
        onTriggered: {
            const now = KeyTimes.now();
            const turns = KeyTimes.heldTurns(from, now);
            const held = [];
            let busy = 0;
            for (let at = 0; at < turns.length; at += 1) {
                const [began, ended] = [turns[at][0], turns[at][1]];
                if (ended <= from || ended >= now)
                    continue;
                busy += ended - began;
                if (ended - began >= 8)
                    held.push([Math.round(began), Math.round((ended - began) * 10) / 10]);
            }
            const [makes, spends, runs] = [Heap.standing().madeInAll, Heap.collected(),
                KeyTimes.ran()];
            console.warn("THREAD " + JSON.stringify({ at: Math.round(now), held,
                turns: turns.length, busy: Math.round(busy),
                made: Math.round((makes - made) * 1000) / 1000,
                collected: Math.round((spends - spent) * 10) / 10,
                ran: Math.round((runs - ran) * 10) / 10, beat: ledge.beat,
                walks: !!ledge.doing?.walk, sums: Probe.take() }));
            probe.from = now;
            probe.made = makes;
            probe.spent = spends;
            probe.ran = runs;
        }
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
            const [t0, m0, s0] = [KeyTimes.now(), Heap.standing().madeInAll, Trots.spent()];
            try {
                framed();
            } finally {
                Probe.add("frame ways", Trots.spent() - s0, 0);
                Probe.add("ledge frame", KeyTimes.now() - t0, Heap.standing().madeInAll - m0);
            }
        }
        function framed(): void {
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
            const hid = ledge.unseen(true);
            ledge.stood(now);
            if (hid && !ledge.unseen(true))
                ledge.later();
            if (now.done) {
                clock.stop();
                ledge.showing = null;
                // At rest, it may be about what's wanted now.
                ledge.later();
            }
        }
    }

    // The ledge closing on where it's laid, on niri's spring (strip()).
    FrameAnimation {
        running: ledge.aside !== 0
        onTriggered: {
            const t = Date.now() - ledge.strode.at;
            ledge.aside = ledge.doing.riding || t >= ledge.slideMs || t < 0 ? 0
                : MarginCat.lags({ x: ledge.strode.from, y: 0 }, t, ledge.spring).x;
        }
    }

    Timer {
        id: fetch

        onTriggered: ledge.later()
    }

    // A plan cut short is made on in the next frame's turn (settle()).
    Timer {
        id: slice

        interval: 1
        onTriggered: ledge.later()
    }

    // How long its way waits on the tiles it asked for (`scouts`).
    Timer {
        id: scout

        interval: Comes.SCOUTS
        onTriggered: ledge.later()
    }

    // Its fall is drawn each frame, beside her or left to itself (grounds()).
    Timer {
        interval: Trots.TICK
        repeat: true
        running: ledge.fall !== null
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
            && !ledge.unwatched && !ledge.rode.on && ledge.fall === null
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

    // What's drawn of all this (MarginCatRow.qml): this, its parent, since a
    // property of its own named as this is would shadow this one's id.
    MarginCatRow {
        ledge: parent
    }
}
