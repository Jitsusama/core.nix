// Whether this desktop marks Joel away from it (Sessions.qml's markedAway),
// and since when. While the mark stands the want bell and the knock make
// no sound, his safe word's knock apart where the machine sets a knock's
// sound at all and sets the word's sender no level under a card
// (`knocks` below), and a word that he's back takes it off: one said at
// night held every sound through the next day at the desk, with nothing
// on the screen to say so. It's a mode, so it never holds unseen: its
// mark stands in the margin, and Now's row says since when.
//
// The row says that word itself, at a press: back at the keys and
// working outside every session he had no session to tell, so the mark
// he could see was one he couldn't take off (a council, 2026-12-12). The
// press runs the machine's door for one (say-back.sh, the harness's
// pi-here.ts), and is offered only where that door is there to run. It
// is his own Return alone: the door takes his word that someone is at
// the keys, and say-back marks the desk so before it asks, which a
// walk from outside, asked by a program of his with nobody there, must
// never have done for it (a council, 2026-12-12).
//
// His keys say that word too, through the same door and with no press
// (`keyed` below): a mark said at 05:25 one night stood until 20:15 the
// next day, most of an hour after his first key, the bell held with it,
// and came off only once he had typed to a session for ten minutes
// (2026-12-13), which his own words say it can't be tied to (Joel,
// 2026-12-11: "we need to have logic to auto-discover when i am back,
// and it can't be tied simply to agentic use"). Once his keys have been
// back in use ten minutes, after a stillness that ended since the mark
// was said, with a key heard in five minutes that follow one another,
// each within two of the next and the newest of them this minute or
// the last, a key at a screen that isn't locked asks the door. That is
// the shell's own reading of keys at this desk (Still.qml), which no
// walk from outside moves; keys a program types are taken for his. A
// sleep of ten minutes or more is such a stillness to the shell, and
// a shell that finds no word kept says his keys back from its own
// start, which is taken as a coming back where it came ten minutes or
// more after the mark was said (AwayKeys.js's back).
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "AwayKeys.js" as AwayKeys
import "AwayMark.js" as AwayMark
import "Drawers.js" as Drawers
import "../launcher/Sprouting.js" as Sprouting

Piece {
    id: piece

    // The mark's words, none where the vocabulary has no such thing, as one
    // a machine sets whole may not: the piece still says the mark stands,
    // and its drawer's sentences are its own where the vocabulary gives
    // none (AwayMark.js's tells).
    readonly property var said: Words.of("on:away").said ?? ({})
    readonly property var tells: AwayMark.tells(Words.of("on:away").tells)
    // What the press's own thing says of it, beside the other acts a walk
    // from outside is refused: what such a walk is told.
    readonly property var pressSaid: Words.of("verb:on:away:back").said ?? ({})
    // Whether the node that says the mark hasn't answered this watch
    // whole: its socket gone, its hello said and its answer not yet here,
    // or no node at all. The mark is kept as last read through each of
    // those (PiSource's markKind, Daemon.qml's answeredThisWatch), so it
    // may have come off since, and the drawer says so. The node's own word
    // isn't read: it turns at the hello, before what is held is this
    // watch's (a council, 2026-12-12).
    readonly property bool unheard: PiSource.markKind?.answeredThisWatch !== true
    // Whether a knock has a sound to make here. The machine may set none
    // (`sounds.addressed`), and then his safe word knocks no more than a
    // message does (Knocks.qml), so the note may promise him no knock.
    // The shell is given "" where the machine sets none. What isn't read
    // is a level the machine sets the safe word's sender
    // (`notices.senders.<name>.level`): the notices daemon keeps the knock
    // back by it as it keeps the sender's cards, always under a card and,
    // at a card, while notices are held. The shell isn't told who sends
    // the word, and no machine here sets it a level, so on one that did
    // the note would promise a knock that isn't made (a council,
    // 2026-12-12).
    readonly property bool knocks: (Options.sounds.addressed ?? "") !== ""
    // What its clock last read, the start of a minute, and whether the
    // clock runs, which it does while the piece is lit and only then:
    // shown so a case holds both (tests/marked-away-clock.qml). The
    // reading is the clock's and can't be written: left open to be set,
    // one write cut it from the clock for good, the line never made
    // again at the tick and the door never looked for again, with
    // nothing said (a council, 2026-12-13). No case can move the clock,
    // so one stands a reading in beside it (`stoodAt`), which the piece
    // reads in the clock's place while it is a time, and moves that as
    // a tick does; set back to none, the clock is read again.
    property real stoodAt: Number.NaN
    readonly property real readAt: Number.isFinite(stoodAt) ? stoodAt : clock.date.getTime()
    readonly property bool ticking: clock.enabled
    // The time as a line is made, asked as the line is: a function, so a
    // case can stand in for it and hold that the side and its reason
    // come from one asking.
    property var madeAt: () => Date.now()
    // The time as a key is heard, a function too, so a case can say when
    // one came and wait on no clock.
    property var keyedAt: () => Date.now()
    // Its side and its drawer's fact (AwayMark.js), made again as the
    // minute turns while it's lit, so "yesterday" is said from midnight,
    // and as the mark changes. It is read against the clock's minute or
    // the time as it is made, whichever is later (AwayMark.js's reading),
    // and `readAt` is named here so the line is made again at the tick,
    // which a case holds by moving what stands in for it.
    // A mark that already stood through a sleep is still read against
    // the old minute until the clock next ticks, so for up to a minute
    // after a wake last night's may read as today's: whether Quickshell's
    // clock reads anew on waking went unread.
    readonly property var line: AwayMark.line(Sessions.markedSince,
        AwayMark.reading(readAt, madeAt()), Object.assign(AwayMark.words(said), {
            date: (date, format) => Qt.formatDate(date, format)
        }))
    // Why the mark's day can't be said, none where it can or no mark
    // stands, and what of that the journal was last told. It is the
    // line's own reason, from the line's one reading, so a row that says
    // only "on" has why. It is told once the event that changed it is
    // over, and only what then stands: the mark and its time are made
    // again one after the other, so inside the event a mark may stand for
    // a moment with the last one's time, or none.
    readonly property string undated: active ? line.undated : ""
    property string undatedTold: ""
    function undatedSettled() {
        if (undated === undatedTold)
            return;
        undatedTold = undated;
        if (undated !== "")
            console.warn(`launcher: Marked Away can't say since when: ${undated}`);
    }
    onUndatedChanged: Qt.callLater(piece.undatedSettled)

    // The machine's door for the press: what says he is back (`says`)
    // and what only looks whether that is there to run (`there`), each a
    // command's words, none on a machine that brings no door.
    readonly property var door: Options.backDoor ?? ({})
    // Whether the door was found there, which a look says by its exit.
    // It is looked for as the piece is lit, at each minute it stands
    // lit until it is found, and at once as a press finds it gone, so a
    // machine whose pi gains the door is offered the press without a
    // restart, and one never found is never offered a press that could
    // do nothing. `looked` counts the looks
    // ended, for a case to wait on (tests/marked-away.qml).
    property bool there: false
    property bool looking: false
    property int looked: 0
    // Whether the door said this machine keeps no mark of its own, as a
    // cloud machine doesn't: no press is offered again while the shell
    // runs, since the answer is the machine's and won't change under it.
    property bool never: false
    // Whether a press is being asked, and what the last became (AwayMark
    // .js's pressed), none before one and once the mark it was made over
    // is gone: come off, or said again with another time (`askedOver`,
    // the time of the mark a press was made over). The door takes the
    // mark off by a file the node reads, so the node's word may come
    // before the door has ended; a press kept then, or kept through a
    // mark said again while the node was unheard, opened the next mark as
    // said back with no press offered (a council, 2026-12-12).
    property bool asking: false
    property var press: null
    property real askedOver: 0
    // The coming back that stood over that mark as the door was asked,
    // 0 where none did (`ask`).
    property real askedFor: 0
    // What a press being asked has ended with so far: its exit and each
    // of its streams, told in whichever order Quickshell tells them.
    property var heard: ({})
    // Whether what is being asked is his keys' and no press, and the
    // coming back his keys last asked for (since when they were back in
    // use, AwayKeys.js's back): each coming back asks once, so a door
    // that refuses is not asked again at every key. A door that
    // answered nothing of its own is asked again by the same coming
    // back, a minute on from the minute's start nearest its end
    // (`keysAgain`, the time from which it may be, none while 0, read
    // against a tick's time as its clock says it, AwayKeys.js's
    // weighed, and left anew by a clock set back, its releft): one
    // swapped under the ask, or a program
    // that failed, spent the one ask, and his keys said nothing more of
    // him all day, with only the journal to say why (a council,
    // 2026-12-13). Each coming back is one a shell sees: a shell started
    // again has asked for none. How long it is left to grows with each
    // ask in a row that ended so (`keysTries`), in whole minutes from
    // the start nearest its end (AwayKeys.js's leftTo), and another
    // coming back starts the count anew (its tried): an answer of the
    // door's own ends the asking for its coming back, a press's answer
    // too, come before his keys asked or after, so nothing is counted
    // after one.
    property bool byKeys: false
    property real keysAsked: 0
    property real keysAgain: 0
    property int keysTries: 0
    // The coming back whose keys were last held back while the node was
    // unheard, which the journal is told of once (`keyed`).
    property real keysHeld: 0
    // Since when his keys have been in use with no second's rest, as
    // the piece heard them come: what the minute's tick counts by.
    property real keysFrom: 0
    // The tally of his keys since they came back (AwayKeys.js's
    // heard): in how many minutes one has been heard. It is kept
    // here alone, so a shell started again has heard none and counts
    // from its start. A key at a locked screen isn't counted, being no
    // one known to be him. The first after a stillness is: the shell
    // says his keys in use once that key is weighed (Still.qml), so it
    // is read here under the coming back it began. Read before, it
    // went uncounted, and the key that ended a sleep was counted
    // under the coming back from before the lid closed, a fifth
    // minute for one touch on waking (a council, 2026-12-14).
    property var keysTally: null
    // The time `keyed` last read the clock at, which a clock since set
    // back reads behind: the tally is dropped then (AwayKeys.js's
    // clocked); the coming back whose drop the journal was last told
    // of, which withholds the line until five minutes are heard anew
    // (AwayKeys.js's latched) or the mark is said again; and the one
    // whose drop it is still owed a line for (`dropTold`).
    property real keysSeen: 0
    property real keysDropped: 0
    property real keysOwed: 0
    // Whether his keys may ask the door at all: a mark stands, the door
    // is there, the machine keeps a mark and nothing has said him back.
    // An ask of theirs sits behind it, and so does the journal's line
    // for minutes dropped, which says they are asked for anew and names
    // the press: read by the ask alone, the line was written on a
    // machine with no door found, where the row offers no press, and
    // after the door had said him back (a council, 2026-12-14). The
    // press's name is not held here: where a machine's vocabulary
    // names none (`offered`), his keys still ask the door and do wait,
    // and the line ends on a press its row doesn't offer.
    readonly property bool keysMay: active && there && !never && press?.kind !== "back"
        && (door.says ?? []).length > 0
    // Whether the row offers the press: while the mark stands, the door
    // is there, none is being asked and none has said him back, the mark
    // then only waiting for the node's word; and where the vocabulary
    // names the act, as one a machine sets whole may not.
    readonly property bool offered: active && there && !never && !asking
        && press?.kind !== "back" && Words.name("verb:on:away:back") !== ""

    function look() {
        const words = door.there ?? [];
        if (!active || there || looking || words.length === 0)
            return;
        looking = true;
        looker.ended = -1;
        looker.command = words;
        looker.running = true;
    }
    // A look is over once its program no longer runs: found where it
    // exited 0, and not where it couldn't be started, which tells no exit.
    function lookSettled() {
        if (!looking || looker.running)
            return;
        looking = false;
        there = looker.ended === 0;
        // A press that found no door says there is none, which the door
        // found makes untrue beside the press now offered (a council,
        // 2026-12-13).
        if (there && press?.doorless === true)
            press = null;
        looked += 1;
    }

    // Says he is back, where the press is offered and only there: a
    // second press while one is asked, or one a walk makes of a row that
    // offers none, does nothing. It is asked only at his own Return in
    // `launcher` (launcher/Sprouting.js's fromJoel, which fails closed):
    // a walk from outside is told why and what does take the mark off,
    // and a press given no launcher, as a row wired wrongly would give
    // it, is written in the journal, nothing on the screen telling why
    // Return did nothing. The piece never arrives (Piece.qml's `arrives`
    // stays false), and must not while this is its guard: a notice's
    // chosen act is run with the launcher and outside any walk
    // (Arrivals.qml), so there the guard reads his Return whoever chose
    // it (HBZALA, 2026-12-12).
    function say(launcher) {
        const words = door.says ?? [];
        if (!offered || words.length === 0)
            return;
        if (!Sprouting.fromJoel(launcher)) {
            if (launcher)
                launcher.walkRefused?.(AwayMark.own(pressSaid, "outside"));
            else
                console.warn("launcher: Say You're Back came with no launcher to say whose "
                    + "Return it was, so the door wasn't asked");
            return;
        }
        press = null;
        ask(words, false);
    }
    // His keys say he is back, with no press: a key come since the last
    // second with none (Still.qml's `inUse`), at a screen that isn't
    // locked, once they have been back in use ten minutes after a
    // stillness that ended since the mark was said, a key heard in five
    // minutes that follow one another (AwayKeys.js's back). It is read, and
    // the key counted, as a key comes and at each minute's tick
    // (`ticked`), since keys in use with no second's rest tell of no key
    // come. Which minute a tick counts, and whether a coming back
    // already asked for asks again, are worked out beside that
    // (AwayKeys.js's counts and asks), where a case reaches each
    // edge. The door is asked as a press asks it, and told besides
    // the time of the mark they were read over, so it takes off no
    // mark said since (AwayKeys.js's over), where
    // it is there and the machine keeps a mark, and never while a press
    // or his keys are being asked or have said him back, nor while the
    // node that says the mark is unheard: the time the mark was said at
    // is then the last one read, and a mark said again since would be
    // taken off by keys that came back before it. Held back so, the
    // journal is told once for that coming back (AwayMark.js's held),
    // and the drawer says the press alone (Drawers.js). A tick first has the
    // shell weigh a line gone unsaid (Still.qml's `weigh`): after a
    // sleep the tick may be the first thing either hears, and keys in
    // use from before the lid closed were counted with nobody there.
    // The clock is read at every call, a tick with no key in use among
    // them, so one set back is seen within the minute and the minutes
    // kept under its old reading are dropped (AwayKeys.js's clocked),
    // which the journal is told where his keys still wait on them
    // (`dropTold`), and a time they were left to ask again at is left
    // anew from the new reading where that is sooner. A drop is
    // weighed once this call's key is counted, so one whose minutes
    // this key makes hands at the keys again is told no more.
    function keyed(ticked) {
        if (ticked === true)
            Still.weigh();
        const now = keyedAt();
        const of = dropped(now);
        keysAgain = AwayKeys.releft(keysAgain, keysTries, keysSeen, now);
        keysTally = AwayKeys.clocked(keysTally, keysSeen, now);
        keysSeen = now;
        const typing = Still.inUse === true && Still.locked !== true;
        const counted = typing ? AwayKeys.counts(ticked, keysFrom, now) : 0;
        if (counted > 0)
            keysTally = AwayKeys.heard(keysTally, Still.all?.state, counted);
        keysDropped = AwayKeys.latched(keysDropped, keysTally, now);
        dropTold(AwayKeys.latched(of || keysOwed, keysTally, now), of === 0);
        if (!typing || !keysMay || asking)
            return;
        const words = door.says ?? [];
        const since = AwayKeys.back(Still.all?.state, keysTally, Sessions.markedSince, now);
        if (!AwayKeys.asks(since, keysAsked, keysAgain, AwayKeys.weighed(ticked, readAt, now)))
            return;
        if (unheard) {
            if (since !== keysHeld)
                console.warn(AwayMark.held());
            keysHeld = since;
            return;
        }
        keysTries = AwayKeys.tried(keysTries, since, keysAsked);
        keysAsked = since;
        keysAgain = 0;
        ask(AwayKeys.over(words, Sessions.markedSince), true);
    }
    // The coming back whose minutes are dropped for a clock read behind
    // at `now` (AwayKeys.js's behind), and 0 where none are or the
    // tally was of no coming back his keys could say him back by (its
    // counting). Read before the tally is dropped.
    function dropped(now) {
        const behind = AwayKeys.behind(keysTally, keysSeen, now) !== "";
        return behind ? AwayKeys.counting(keysTally, Still.all?.state, Sessions.markedSince) : 0;
    }
    // Tells the journal that the minutes his keys were heard in were
    // dropped for a clock read behind, where they wait on them: `owed`
    // is the coming back the drop was of, his keys may ask the door
    // (`keysMay`), may yet ask it for that coming back (AwayKeys.js's
    // yet) and no ask is in flight. A drop not told as it happened is
    // weighed again at each call (its settled), so one made while an
    // ask was in flight or the door was looked for is told once they
    // do wait, in words that say it was before (`late`), and never
    // once its minutes are heard anew (`keyed`). Once for a drop: the
    // coming back it was told of withholds the line until five minutes
    // are heard anew or the mark is said again.
    function dropTold(owed, late) {
        const since = AwayKeys.begun(Still.all?.state, Sessions.markedSince);
        const became = AwayKeys.settled(owed, since, { may: keysMay,
            yet: AwayKeys.yet(since, keysAsked, keysAgain), asking: asking });
        keysOwed = became.owed;
        if (!became.tell || since === keysDropped)
            return;
        keysDropped = since;
        console.warn(AwayKeys.behindSaid(late));
    }
    // Asks the door, for a press or for his keys (`keys`), keeping the
    // mark it is asked over and the coming back that stands over it
    // (AwayKeys.js's standing), which its answer is the door's word for.
    function ask(words, keys) {
        heard = {};
        byKeys = keys;
        askedOver = Sessions.markedSince;
        askedFor = AwayKeys.standing(Still.all?.state, askedOver);
        asking = true;
        sayer.command = words;
        sayer.running = true;
    }
    // One part of the press's end is told, and the press is settled once
    // the event that told it is over (`saySettled`).
    function sayEnded(part, value) {
        if (!asking)
            return;
        heard[part] = value;
        Qt.callLater(piece.saySettled);
    }
    // A press is concluded once its exit and both its streams are told,
    // and what it became is read from the three (AwayMark.js's pressed).
    // A program that couldn't be started ends neither stream and tells
    // no exit, only that it no longer runs, and is concluded as a fault
    // of ours; so is one a signal ended, which is told apart.
    function saySettled() {
        if (!asking)
            return;
        if (!sayer.running && heard.code === undefined) {
            concluded(-1, "", "couldn't be started", false);
            return;
        }
        if ([heard.code, heard.out, heard.err].includes(undefined))
            return;
        concluded(heard.code, heard.out, heard.err, heard.signalled === true);
    }
    // What the press became is kept for the row and its drawer, and
    // written in the journal, which is all that tells afterwards why a
    // mark still stood: the row forgets a press as the mark comes off,
    // and keeps none that ends once its mark is gone. A fault is written
    // as one, with all its program left, since the drawer says none of it,
    // and a door that said no line is written so (AwayMark.js's written).
    // A press that found no door to ask is no press to offer again: the
    // door was there when last looked for and has gone since, and the
    // row went on offering a press that did nothing (a council,
    // 2026-12-13). It is looked for again at once, since a door swapped
    // under a press is back within the moment, and the look that
    // follows each minute finds one that comes back later.
    // What his keys asked is kept for the row only where it said him
    // back: he made no press, so a door that refused them leaves the row
    // as it was, and the journal alone says why. A door that was gone
    // or a program that failed is no answer of the door's, so his
    // keys may ask again, a minute on and then later each time
    // (AwayKeys.js's retries and leftTo), timed from when this one
    // ended. A press the door answered (AwayKeys.js's answered) is its
    // word for the coming back that stood, as it was asked, over the
    // mark it was made over (`ask`), so a time his keys were left to
    // ends with it, and they ask no more for that coming back whether
    // they had asked yet or not: left standing, they asked the door
    // again with no press, after its own answer to one, and a press it
    // refused before their first ask ended nothing (two councils,
    // 2026-12-14). Read as the door ended, a door slow enough to end
    // under the next coming back spent that one's ask (a later
    // council, that day). An ask of theirs that
    // say-back made bare, the door taking no mark's time, is written
    // as that (AwayKeys.js's bare).
    function concluded(code, out, err, signalled) {
        const became = AwayMark.pressed(code, out, err, signalled);
        if (became.doorless === true)
            there = false;
        if (byKeys && AwayKeys.retries(became)) {
            keysTries += 1;
            keysAgain = AwayKeys.leftTo(keyedAt(), keysTries);
        }
        if (!byKeys && AwayKeys.answered(became)) {
            keysAgain = 0;
            keysAsked = askedFor || keysAsked;
        }
        const says = AwayMark.written(code, became, byKeys, AwayKeys.bare(err));
        if (says.warns)
            console.warn(says.text);
        else
            console.info(says.text);
        never = never || became.kind === "never";
        asking = false;
        if (!byKeys || became.kind === "back")
            press = active && Sessions.markedSince === askedOver ? became : null;
        if (became.doorless === true)
            look();
    }

    onActiveChanged: {
        if (active)
            look();
        else
            press = null;
    }
    onReadAtChanged: {
        look();
        keyed(true);
    }
    Connections {
        target: Still
        function onInUseChanged() {
            if (Still.inUse === true)
                piece.keysFrom = piece.keyedAt();
            piece.keyed(false);
        }
    }
    // A mark said again with another time is another mark.
    Connections {
        target: Sessions
        function onMarkedSinceChanged() {
            piece.press = null;
            piece.keysDropped = 0;
        }
    }
    Component.onCompleted: look()

    active: Sessions.markedAway
    value: line.value
    title: Words.name("on:away")
    context: AwayMark.note({ asking: asking, kind: press?.kind ?? "" }, said, knocks)
    // Stays, so he reads what the press became on the row he pressed.
    actions: offered ? [{
        glyph: Words.glyph("verb:on:away:back"),
        name: Words.name("verb:on:away:back"),
        verb: Words.verb("verb:on:away:back"),
        stays: true,
        run: shell => piece.say(shell?.launcher)
    }] : []
    // The whole day it has stood since and how it comes off, under Now's
    // row, which says what it holds as the row's note (Drawers.js). A
    // press being asked still reads as the way off.
    drawer: () => Object.assign({ title: piece.title }, Drawers.away({
        since: piece.line.whole,
        unheard: piece.unheard,
        offered: piece.offered || piece.asking,
        press: piece.press
    }, {
        named: id => Words.name(id),
        said: piece.said,
        tells: piece.tells
    }))

    SystemClock {
        id: clock
        enabled: piece.active
        precision: SystemClock.Minutes
    }

    // Each is settled once the event that told of its end is over, never
    // inside it: what follows may run the same program again, which
    // Quickshell starts only once it has let the last one go.
    Process {
        id: looker
        property int ended: -1
        onExited: code => looker.ended = code
        onRunningChanged: Qt.callLater(piece.lookSettled)
    }
    Process {
        id: sayer
        // An exit by a signal is no exit of the door's.
        onExited: (code, status) => {
            piece.sayEnded("signalled", status !== 0);
            piece.sayEnded("code", status === 0 ? code : -1);
        }
        onRunningChanged: Qt.callLater(piece.saySettled)
        stdout: StdioCollector {
            onStreamFinished: piece.sayEnded("out", text)
        }
        stderr: StdioCollector {
            onStreamFinished: piece.sayEnded("err", text)
        }
    }
}
