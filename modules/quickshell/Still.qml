pragma Singleton
// How long Joel's keys and pointer have been still, whatever keeps the
// screen awake, for what should hold only while he's gone a good while:
// the want bell is silent once they've been still an hour (his words,
// 2026-12-11: "i am fine if our logic for away gets extended, any time i
// do not interface with the computer for an hour, but then, we need to
// have logic to auto-discover when i am back, and it can't be tied simply
// to agentic use"). His first key or pointer after it says him back, with
// nothing typed to any session. Away.qml's ten minutes heed a window
// asking the compositor to stay awake, and are for what may change his
// screen; this heeds none, since a call or a video left on holds that
// count all night with nobody there.
//
// It says so in $XDG_RUNTIME_DIR/quickshell-still, one JSON line written
// whole by rename at each change and again each minute, for what outside
// the shell asks whether he's at the machine: {"word":"still","since":S,
// "said":N,"locked":L} once ten minutes have passed with no key, S his
// last; or {"word":"here","since":T,"still_from":S,"said":N,"locked":L},
// T his first key after such a stillness and S when it began; a shell
// that found no line from one before, as the first of a session does,
// says T its own start and S 0. Each time is in milliseconds since 1970. L is
// whether the lock is asked for or up as the line is said, Lock.qml's
// `held`, the same word the want bell reads (shell.qml binds both); a
// line without it, as a shell before this wrote, reads as not locked. A
// reader takes a line said over three minutes ago, missing or unreadable
// as unheard. It holds the word, its times and the lock's word, and no
// key he typed nor the window it went to.
//
// A key at a locked screen is a password being typed, by him or not, so
// it moves neither the word nor its times, and a reader takes both as
// they stand whatever L says: a stillness lasts through such a key; ten
// minutes under a lock are a stillness from the lock's asking, whatever
// was pressed at it; and he's here again from the lock let go with keys
// in use, as his password's last key is, or from his first key after one
// a program let go (Stillness.js). A "here" said locked is his from
// before the lock, and within ten minutes of its asking the line says
// still. Someone pressing keys at the moment a program lets the lock go
// is taken for him: nothing here tells the two apart.
//
// The compositor counts a monitor's time from its making, so a shell a
// switch restarted an hour into a stillness would say him here for an
// hour more, and the bell would ring through the rest of a night. So a
// shell starting reads the line the one before it left: where that says
// "still", this one says so too until its first second has passed with no
// key, then asks who's marked at the machine (swayidle-away's
// someone-at-the-machine, there from a key until two minutes after the
// last). Nobody marked leaves the stillness as it began; someone marked,
// or a key, says him here from then. Where no watcher keeps that mark, a
// key between the two shells isn't seen, and his keys read still until
// his next.
//
// A machine asleep runs no shell, so neither count of still minutes
// passes and no line is said: a lid closed inside ten minutes of his last
// key left him read as here from before it for as long as it stayed
// closed and after, and a mark that he's away, said as he left, stood
// through the next day's keys, which take it off only once he's been
// back since after it. The line is said each minute, so each thing
// heard is first weighed against when it was last said (`heard`): ten
// minutes or more are a stillness from then.
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import QtQuick
import "Stillness.js" as Stillness

Singleton {
    id: root

    // The word and its times, whether the shell before left a look owed,
    // and what the lock holds of them (Stillness.js's begun).
    property var all: Stillness.begun(Stillness.unseen(), false)
    // When the line was last written, which is also the clock the hour is
    // read by: it moves each minute, so the hour is said within one.
    property real said: 0
    readonly property bool gone: Stillness.hourGone(all.state, said)
    // Whether a key has come since the last second with none. Not the
    // monitor's own word, which says no stillness for a shell's first
    // second whether or not a key came in it. It moves only once the
    // key that moved it is weighed (`stilled`), so what reads it as it
    // changes reads the word that key gave: the mark that he's away
    // counts his keys by it (pieces/MarkedAway.qml), and read the
    // word from before a sleep at the key that ended it (a council,
    // 2026-12-14). A line gone unsaid forgets it (`heard`).
    property bool inUse: false
    // Whether the lock is asked for or up, which shell.qml binds to
    // Lock.qml's `held`. The line says it at each change, and keys in use
    // as it's let go say him here.
    property bool locked: false
    onLockedChanged: {
        heard(locked ? Stillness.locking : Stillness.letGo(inUse));
        say();
    }

    // The line is written whatever the start found, and a start that
    // found none says so in the journal once it is.
    Component.onCompleted: {
        const begins = Stillness.started(Stillness.read(kept.text()), Date.now());
        write(begins.all);
        if (begins.said !== "") {
            console.info(`still: ${begins.said}`);
        }
    }

    // Says the line again as it stands, weighed first as anything heard
    // is: the minute's saying may be the first thing after a sleep, and
    // said unweighed its line closed the gap a sleep is read from.
    function say(): void {
        weigh();
        write(all);
    }

    // Weighs a line gone unsaid with nothing else heard, for a reader
    // about to trust what is kept here: the mark that he's away counts
    // his keys at its own minute's tick, which after a sleep may come
    // before anything is heard here, and counted keys in use from
    // before the lid closed (a council, 2026-12-14).
    function weigh(): void {
        heard(all => ({ all, said: "" }));
    }

    // Writes the line for `next` and only then keeps it and when it was
    // written. The write is asked of a file that blocks on it and has
    // returned before anything else moves: the hour, which is read from
    // what is kept here, was said gone or back before its line was
    // written, at a start and in a look (a council, 2026-12-12). A
    // write that fails says nothing yet and is kept as written all the
    // same.
    function write(next: var): void {
        const now = Date.now();
        kept.setText(Stillness.line(next.state, now, locked));
        all = next;
        said = now;
    }

    // What one thing heard gives (Stillness.js): kept, and where it has
    // words for the journal, written on the line and then said there,
    // so the journal's word follows a write that was asked and had
    // returned. Said first, a reader of the journal found the line of
    // a moment before: a check of a start that had done the right
    // thing failed at a gate on the line the shell wrote as it started
    // (2026-12-12).
    function take(heard: var): void {
        if (heard.said === "") {
            all = heard.all;
            return;
        }
        write(heard.all);
        console.info(`still: ${heard.said}`);
    }

    // Everything heard comes through here, so that none is weighed
    // before a sleep is: `what` answers what the thing heard gives, from
    // what is kept and the time, once a line that went unsaid ten minutes
    // or more has been taken as the stillness it was. The order is
    // Stillness.js's (`heard`), which its cases hold; each of its steps
    // is taken here as it comes, with nothing heard between them. A
    // line that had gone unsaid then has keys in use forgotten: that
    // was known from before the gap, where a lid closed on his last
    // touch leaves it standing with nobody there. And the line is
    // written where no step wrote it, so the gap is found once: left
    // open, the next thing heard was weighed as the first after a
    // sleep too, and a lock let go by his own keys said nobody here.
    function heard(what: var): void {
        const now = Date.now();
        const woken = Stillness.gapped(said, now);
        for (const step of Stillness.heard(all, said, now, what)) {
            take(step);
        }
        if (!woken) {
            return;
        }
        inUse = false;
        if (Stillness.gapped(said, now)) {
            write(all);
        }
    }

    // A second with no key, or a key after one. The first second without
    // one asks who's marked at the machine, where a stillness is owed a
    // look.
    function stilled(still: bool): void {
        if (!still) {
            heard(Stillness.keyed);
        }
        inUse = !still;
        if (still && all.owed) {
            someone.reload();
        }
    }

    // Ten minutes with no key or pointer, as the compositor counts
    // them, and the line said at once with it. Named here so that a
    // check can stand it in after a sleep: weighed before the sleep,
    // it began the stillness ten minutes before the waking, and the
    // saying after it found a stillness already said and no sleep.
    function tenStill(): void {
        heard(Stillness.stilledTen);
        say();
    }

    // Whether someone is marked at the machine, heard once that's asked.
    // A key come since has said what the look would, or waits on the lock.
    function settle(there: bool): void {
        if (quiet.isIdle) {
            heard((all, now) => Stillness.marked(all, there, now));
        }
    }

    IdleMonitor {
        id: quiet
        timeout: 1
        respectInhibitors: false
        onIsIdleChanged: root.stilled(isIdle)
    }

    IdleMonitor {
        timeout: 600
        respectInhibitors: false
        onIsIdleChanged: {
            if (isIdle) {
                root.tenStill();
            }
        }
    }

    // Ten minutes under a lock, from each asking: a stillness from then,
    // which a key at the locked screen would otherwise put off for as long
    // as someone pressed one every ten minutes. It's the stillness' own ten
    // minutes, counted from the lock where the compositor counts from the
    // last key, anyone's.
    Timer {
        interval: 600000
        running: root.locked
        onTriggered: root.heard(all => Stillness.lockedLong(all))
    }

    // The line is said again each minute, so a reader can tell a shell
    // that stopped from one with nothing new to say: one over three
    // minutes old is unheard. No shorter wait is owed anything, and the
    // hour is read by the same clock.
    Timer {
        interval: 60000
        repeat: true
        running: true
        onTriggered: root.say()
    }

    FileView {
        id: kept
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/quickshell-still`
        printErrors: false
        // Read as the shell starts, before its own first line goes over it.
        blockLoading: true
        blockWrites: true
        // Whole by rename, so a reader never finds half a line.
        atomicWrites: true
    }

    FileView {
        id: someone
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/someone-at-the-machine`
        printErrors: false
        onLoaded: root.settle(true)
        onLoadFailed: root.settle(false)
    }
}
