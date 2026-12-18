pragma Singleton
// Whether Joel is away from the machine, for what may change his screen
// only while he's gone: a hosted session's viewer opening by itself
// (Sessions.qml's viewKept and Reopen Them All). Away is nothing typed or
// moved for ten minutes, as the session moves' own rule has it, and never
// while something keeps the screen awake, as a call or a video does, since
// he's most likely there, listening or watching. Once away he is away
// until his next key, whatever comes to keep the screen awake since: each
// notice drawn with nobody there kept the screen for a moment, and the
// mark read "here" for ten minutes after each (home, 2026-12-14, 13:00Z
// to 13:10Z). A shell just started has
// seen no idle yet, so it starts with him there: a switch restarting it
// opened two viewers on a new workspace while he was (OSPHT4 [0762284c],
// 13:41:38 on 11 November).
//
// Unless the shell before it said him away as it ended. The compositor
// counts a monitor's ten minutes from its making, so a shell a switch
// restarted while he was gone said "here" for ten minutes more, and what
// waits for him to be away waited with it at every switch: on 9 December
// the mark read "here" from 12:08:35Z to 12:18:34Z and from 14:12:31Z to
// 14:22:35Z with nobody there. So the shell keeps its last word past its
// end, in quickshell-away-kept beside the mark, which nothing but a
// starting shell reads. One starting where that says "away" owes him a
// look: once a second has passed with no key, and nobody is marked at the
// machine, he's away still, until his next key. The mark of someone there
// is swayidle-away's someone-at-the-machine, kept by a watcher a switch
// leaves running, there from a key until two minutes after the last, so a
// key between the old shell's last word and this one's first second shows
// in it. A key, that mark, or a shell before that said "here" leaves him
// there, as any start did. Where no watcher keeps that mark, such a key
// isn't seen, and he's away until his next.
//
// It says so in $XDG_RUNTIME_DIR/quickshell-away too, "away" or "here",
// written as the shell starts and whenever it changes, for what outside
// the shell waits on him: an agent's question parks on his look list
// rather than holding its session while he's gone (the harness's ask
// tool). That mark and the word kept beside it say away while the look is
// owed too (`said`), so a shell's first word is the one the shell before
// it left: written "here" as it loaded and "away" a second on, the mark
// read here at every start and hand-over with nobody there, and a shell
// ended inside that second left "here" to the next. What the shell opens
// by itself still waits on `now`, which that second settles, since it
// mustn't open with him there. A locked screen isn't folded in, since that would also gate
// Reopen Them All; readers read quickshell-locked beside it. The unit
// removes the file when the shell stops (home.nix), so a dead shell
// never says he's away; the word kept beside it stays, for the next shell
// alone.
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import QtQuick

Singleton {
    id: root

    readonly property bool now: gone || before
    // Away by this shell's own reading: `after` seconds came with no key and
    // nothing keeping the screen awake, and no key has come since.
    property bool gone: false
    // How long with neither says him away, in seconds: ten minutes. A
    // check's shell asks for less, so it waits on no ten minutes.
    property int after: 600
    // Away since before this shell started, by the shell before it (above).
    property bool before: false
    // The shell before said him away, and this one's first second hasn't yet said whether
    // he still is.
    property bool owed: false

    // What the mark and the word kept say: away while the look is owed too, as the shell
    // before left it, until this shell's first second, a key or someone marked says other.
    readonly property bool said: now || owed

    onSaidChanged: say()
    Component.onCompleted: {
        owed = kept.text().trim() === "away";
        say();
    }

    function say(): void {
        const word = root.said ? "away\n" : "here\n";
        mark.setText(word);
        kept.setText(word);
    }

    // A second with no key, or a key after one. A key ends what held from before and what was
    // owed; the first second without one asks who's marked at the machine.
    function stilled(still: bool): void {
        if (still) {
            if (owed) {
                someone.reload();
            }
            return;
        }
        const held = before || gone || owed;
        owed = false;
        before = false;
        gone = false;
        // Said once the mark is written (onSaidChanged), as settle's word
        // is: said first, a reader of the journal found the mark still
        // saying away (a council, 2026-12-12).
        if (held) {
            console.info("away: a key, so Joel is here again");
        }
    }

    // Whether someone is marked at the machine, heard once that's asked. Asked only while a
    // look is owed and no key has come, so a read made as the shell starts settles nothing.
    function settle(there: bool): void {
        if (!owed || !quiet.isIdle) {
            return;
        }
        // Before what was owed is let go, so the mark never says here between the two.
        before = !there;
        owed = false;
        console.info(there
            ? "away: the shell before said Joel away, but someone is marked at the machine,"
            + " so he's here"
            : "away: the shell before said Joel away and nobody is marked at the machine, so"
            + " he's away still");
    }

    IdleMonitor {
        id: idle
        timeout: root.after
        respectInhibitors: true
        // Only its going idle is read: what ends it may be no key of his.
        onIsIdleChanged: {
            if (isIdle && !root.gone) {
                root.gone = true;
                // Told as a key's end of it is, so the journal holds both.
                console.info(`away: no key in ${root.after} s and nothing keeping the screen`
                    + " awake, so Joel is away");
            }
        }
    }

    // Of keys alone, whatever keeps the screen awake, since it ends what
    // only a key ends. Read with that, as the ten minutes above are,
    // anything coming to keep the screen ended its second as a key does:
    // a shell that started with him away wrote "a key, so Joel is here
    // again" as a notice was drawn with nobody there, and said him here
    // from then on (home, 2026-12-14 12:49Z).
    IdleMonitor {
        id: quiet
        timeout: 1
        respectInhibitors: false
        onIsIdleChanged: root.stilled(isIdle)
    }

    FileView {
        id: kept
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/quickshell-away-kept`
        printErrors: false
        // Read as the shell starts, before its own first word goes over it.
        blockLoading: true
        blockWrites: true
    }

    FileView {
        id: someone
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/someone-at-the-machine`
        printErrors: false
        onLoaded: root.settle(true)
        onLoadFailed: root.settle(false)
    }

    FileView {
        id: mark
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/quickshell-away`
        printErrors: false
        // A word in memory, so written before anything reads it.
        blockWrites: true
    }
}
