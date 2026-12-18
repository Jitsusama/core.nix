pragma Singleton
// What For You holds that waits on Joel, counted once (pieces/Holding.js)
// for For You's own row (launcher/Now.qml's waitsNow; Y2YBTS,
// 2026-11-09), and how many of them need him now, which the margin's tray
// (pieces/ForYou.qml) says and is lit by. The sessions, the to-dos and
// the notices it hears itself. The looks are the to-do daemon's stream
// (modules/to-do), which it holds here, so one left while the launcher
// is closed is counted, as WCJQSG asked (2026-11-09): one Rust
// daemon per domain, heard, never a folder watched in the shell. Now
// takes them from it, with Joel's acts laid over them until the daemon
// says them too, and sets those that wait here, as it sets what the
// launcher's sources give, since only it holds those.
import qs
import Quickshell
import QtQuick
import "Hearing.js" as Hearing
import "launcher/ForYouAsks.js" as ForYouAsks
import "launcher/ForYouCells.js" as ForYouCells
import "launcher/LookWants.js" as LookWants
import "pieces/Holding.js" as Holding

Singleton {
    id: forYou

    // What the agents left Joel to look at that waits, and what the
    // launcher's other sources give him to do, as Now last took them.
    property var looks: []
    property var given: []
    // The ids of the want-looks Joel answered and the node took, as Now last took them.
    property var wantsTaken: []
    // A session's own notices Now lists with its cell's (Holding.js's joined).
    property var joined: []
    // How many sessions stand not presenting with others waiting on them, each a
    // thing to do of its own in For You (launcher/Now.qml's standing), as Now last
    // listed them without those he put off: read from the sessions' records, where
    // nothing else here counts them.
    property int stands: 0
    // How many of those counted sit inside rows Joel took out of For You
    // (launcher/Now.qml's takenOut), which the count leaves out, as Now
    // last worked it out.
    property int out: 0
    // How many of what it holds need Joel now, as Now last banded them
    // (launcher/Now.qml's needsNow): all but the looks and the things to
    // try that only wait. The tray lights for these and says their number.
    property int needs: 0
    // How many of those are somebody waiting on his answer, as Now last
    // banded them (launcher/Now.qml's asksNow): what a session asks him,
    // what blocks one, and a look that takes his answer. The puppy on the
    // ledge stands for these (pieces/ForYou.qml).
    property int asks: 0
    // The program, in lower case, of each critical notice put away unread
    // that `needs` counts (launcher/Now.qml's criticalShown), so the margin
    // lays no second letter for one whose program shows there itself
    // (pieces/Piece.qml's noticed).
    property var noticed: []
    // The looks' stream, which Now takes them from and asks to settle one.
    readonly property var lookStream: toDo

    // The to-do daemon's looks, each a look file whole, watched while the
    // shell runs; a change to the looks folder is told as it happens, so
    // nothing is polled and nothing wakes while none changes.
    Daemon {
        id: toDo

        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/to-do.sock`
        kind: "look"
        // Its watch is every look there is, so one held that it no longer
        // says went while the shell wasn't hearing.
        answersWhole: true
    }
    // A session whose want is a look, as a cloud room's session raises one, counts as the look
    // it is, once, and not at all while it asks nothing back, as a look from a file
    // (launcher/LookWants.js); read here, since Now sets only the looks from files.
    // So does a look a session raised beside what it leads with, which rang for nothing and
    // stood in no list: its session as led by that look (ForYouAsks.js's ledByLook), where
    // the look reads as one and still stands, not put off. One that asks him something
    // stands while he can act on it from here and, for the minute of a redial, while he
    // could before its machine's link dropped (Sessions.standingThrough), as a row asked
    // beside a first does: it left his looks as the link dropped and came back with it.
    // One that only shows him something is his to read though its machine is out of
    // reach, as one a session leads with is (Sessions.qml's shownBeyondReach), so a link
    // that drops takes it from no list.
    readonly property var wantLooks: LookWants.looks(Sessions.wanting.concat(ledBeside))
    readonly property var ledBeside: Sessions.running.concat(Sessions.parked).map(ledBy)
        .filter(one => one !== null)
    function ledBy(session) {
        const led = ForYouAsks.ledByLook(session);
        const look = led === null ? null : LookWants.look(led);
        return look !== null && askedBeside(led, look.shows) !== undefined ? led : null;
    }
    // The thing the daemon serves for the look `led` is led by, among what its session asks
    // that he hasn't put off: all of it where `shown`, else what he can act on from here
    // or rides its machine's redial.
    function askedBeside(led, shown) {
        const asked = shown ? Sessions.asksStanding[String(led.address).toUpperCase()] ?? []
            : Sessions.standingThrough(led);
        return asked.find(one => ForYouAsks.sameAsk(led.presence.wants, one));
    }
    // For how many seconds the look `led` is led by rides its machine's redial, or 0: one
    // that asks him something, weighed on the thing the daemon serves for it. One that
    // only shows him something rides nothing, as one a session leads with doesn't. One
    // in reach rides nothing either, and its look isn't read to say so: this is asked of
    // every such session at each move of any.
    function ridesBeside(led) {
        if (led?.reachable !== false)
            return 0;
        const look = LookWants.look(led);
        const asked = look === null || look.shows ? undefined : askedBeside(led, false);
        return asked === undefined ? 0 : Sessions.besideNotReached(led, asked);
    }
    // The daemon's name for the ask the look `one` raised beside a first came in, which its
    // Save It for Later names: put off by its session's own name, the first went in its place.
    function knownBeside(one) {
        const led = ledBeside.find(each => each.address === one.want.address);
        return String((led ? askedBeside(led, one.shows) : undefined)?.known ?? "");
    }
    // What a session asks him beside its first that has a row of its own: each thing but
    // the look it raised beside (ForYouAsks.js's beside), whether that look stands among
    // his looks just now or left them with its machine's link, so a redial makes no row
    // of a look that had none. Each says for how many `seconds` it rides that redial,
    // weighed on the thing as the daemon serves it, which the row is made by: the copy
    // `beside` hands on may have lost the answers it is reached by. One that asks nothing
    // beside a first, as most do, is passed over before its look is read: this is asked
    // of every session at each move of any.
    function besideOf(session) {
        const through = Sessions.standingThrough(session);
        if (!through.some(one => one?.beside === true))
            return [];
        const led = ForYouAsks.ledByLook(session);
        const laid = led !== null && LookWants.look(led) !== null ? led.presence.wants : null;
        return ForYouAsks.beside(through, session.presence, laid)
            .map(one => Object.assign({}, one, { seconds: Sessions.besideNotReached(session,
                through.find(each => each.known === one.known) ?? one) }));
    }
    // Whether a notice names no session here nor one to reopen
    // (ForYouCells.js's lone), which Holding.js and Lately.js ask only of
    // a critical notice of pi's, unread, that never had a card: the
    // sessions are read only then, so what reads this moves with them
    // only while one such is kept. One naming a cell isn't lone until the
    // node's sessions were heard once (Sessions.heard), since a session
    // not yet heard would read as one gone, and its notice would lie as a
    // letter and be listed in Desktop only until they came. A node that
    // hasn't answered a minute on isn't waited for longer: its sessions'
    // notices are then nobody's to list, and one that's critical would
    // reach him nowhere for as long as it stayed down.
    function lone(notice) {
        return forYou.alone(notice);
    }
    // Whether that minute has passed with the node unheard, said once in
    // the journal, as is its answering after, since its sessions' critical
    // notices are listed as of sessions gone from then until it answers.
    // A machine in no realm has no node to hear (Sessions.holds), so none
    // is waited for there and nothing is said.
    property bool lapsed: false
    readonly property bool known: !Sessions.holds || Sessions.heard
    onKnownChanged: {
        if (forYou.known && forYou.lapsed)
            console.warn("for you: the node's sessions are heard, so a notice of pi's is listed"
                + " by its session again");
    }
    Timer {
        interval: 60000
        running: !forYou.known
        onTriggered: {
            forYou.lapsed = true;
            console.warn("for you: the node's sessions weren't heard a minute on, so a critical"
                + " notice of pi's is listed as of a session gone until they are");
        }
    }
    // Made as the sessions change and asked of each notice, so the
    // sessions are indexed once for them all (ForYouCells.js's raisedBy).
    readonly property var alone: ForYouCells.lone(
        [].concat(Sessions.running ?? [], Sessions.parked ?? []), Sessions.toReopen,
        forYou.known || forYou.lapsed)
    // Run as the notices' history is set while an opening listens, it says
    // what it took, so a stall keeping a line from notices names it
    // (Hearing.js's telling).
    readonly property var holds: {
        const from = Hearing.reading();
        const held = Holding.held({
            wanting: LookWants.asking(Sessions.wanting),
            toDo: WaitingOnYou.now,
            looks: looks.concat(wantLooks.waiting.filter(one => !wantsTaken.includes(one.id))),
            given: given,
            toReopen: Sessions.toReopen,
            notices: Notices.history,
            joined: joined,
            lone: lone,
            // The notices with a card up, those still open and not resting.
            onScreen: Object.keys(Notices.live).filter(id => !(id in Notices.resting))
        });
        Hearing.read(() => "For You's holding after", from);
        return held;
    }
    // How many things sessions ask him beside their first, each a row of its own in
    // For You (launcher/Now.qml's besideAsks), so each counts as one: a session whose
    // first ask only shows him something, or is put off, isn't among those wanting,
    // and For You's own row said nothing waits while a question of its own did.
    // Counted with the rest before what he took out is taken off, which counts them.
    readonly property int beside: besideEach.length
    // Each of them beside its session, { session, one }, in the sessions' order: the one
    // list their count here and For You's rows of them both read, so a session's move
    // asks each session once. Each had asked every session itself, twice at each move of
    // any: 29 of the 99 ms ten moves among 170 sessions took in the keys lab
    // (2026-12-16). It says what it took by name as an opening listens.
    readonly property var besideEach: Hearing.reader("For You's beside after", () => {
        const each = [];
        for (const session of Sessions.running.concat(Sessions.parked)) {
            for (const one of besideOf(session))
                each.push({ session, one });
        }
        return each;
    })
    // What sessions asked that the agents daemon keeps while each is unheard
    // (Sessions.unheardAsks), each a row of its own in For You made of its record
    // (launcher/Now.qml's unheardRow), so each counts as one: no session stands
    // behind it to be among those wanting. Never one whose session still stands
    // among those, as one riding its machine's redial does: that one's row is its
    // session's, and one ask is one row and counted once.
    readonly property var unheardAsks: (Sessions.unheardAsks ?? []).filter(record =>
        !Sessions.wanting.some(session => String(session.address ?? "").toUpperCase()
            === String(record.address).toUpperCase()))
    readonly property int count: Holding.count(holds, out,
        beside + unheardAsks.length + stands)
}
