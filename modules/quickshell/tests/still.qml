// The shell's word on how long Joel's keys have been still, alone, from the
// account's own file beside it, for a check that starts it on a real niri
// (modules/quickshell/tests/still-starts-as-it-ended-on-niri.sh) rather than
// in a machine. It says whether the hour is gone as it starts and each time
// that changes, so the check reads the last of these once Still's look is
// said and waits on no time of its own. It says each write of the line as
// Still says it made one: when, whether a look is owed with it, and the
// line as this shell reads it back from the file there and then, so the
// check holds a look's line to be in the file before the look is said,
// and a start that owes no look to say so as it starts, by the order of
// this log alone. It says too when two seconds have passed with no key, a
// second after a look would have been, for a start that owes none.
//
// Started with STILL_CHECK_SLEPT it then stands in for a machine that
// slept, which no check can make one do: it puts when Still last said its
// line eleven minutes back, says the time it put, and gives Still the
// first thing it hears after. For `tick` that is the line said as the
// minute's tick says it, which unweighed would close the gap a sleep is
// read from; for `lock` it is the lock asked for, which weighed before
// the sleep would have the stillness begin at the lock's asking; for
// `key` it is a key, which weighed before the sleep found him here from
// before it and changed nothing; for `ten` it is ten still minutes,
// which weighed before the sleep began the stillness ten minutes before
// the waking. For `used` a key comes before the sleep and the tick
// after it, and for `unlock` the lock is asked for and a key comes at
// it before the sleep, and the lock is let go after: keys in use from
// before a sleep say nothing of who is there after it. For `pressed` the
// lock, a key at it and ten still minutes all come before the sleep, and
// after it a key at the lock and then the lock let go: a gap is found
// once, so the unlocking his own keys make says him here. A key and the
// ten minutes enter at the functions Still's own monitors call
// (`stilled`, `tenStill`), not at the compositor, which nothing here
// can have tell of one. It says too each time Still's word on keys in
// use moves, with the line's word and times as they stand then, so the
// check holds that a key is weighed before keys are said in use.
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import QtQuick

ShellRoot {
    id: root

    // Still is made at its first use, so the root names it as the shell starts.
    readonly property bool gone: Still.gone
    onGoneChanged: say()
    // When Still last wrote its line. Still moves it once the write has
    // returned, so the file is read here with nothing between the two.
    readonly property real written: Still.said
    onWrittenChanged: wrote()
    readonly property bool used: Still.inUse
    onUsedChanged: {
        const state = Still.all.state;
        console.info(`still check: keys in use ${root.used ? "yes" : "no"}, the word `
            + `${state.word} since ${state.since} with a stillness from ${state.stillFrom}`);
    }
    Component.onCompleted: {
        say();
        wrote();
    }

    // What a sleep leaves the shell: a line last said long ago, and then
    // something heard. Moving when it was said has `wrote` say a write
    // that wasn't one, which the check reads past: it judges the last
    // write before Still's own word.
    function slept(heard: string): void {
        const locks = ["unlock", "pressed"].includes(heard);
        if (locks) {
            Still.locked = true;
        }
        if (locks || heard === "used") {
            Still.stilled(false);
        }
        if (heard === "pressed") {
            Still.tenStill();
        }
        Still.said -= 660000;
        console.info(`still check: asleep, the line last said at ${Still.said}`);
        if (heard === "lock") {
            Still.locked = true;
        } else if (heard === "key" || heard === "pressed") {
            Still.stilled(false);
        } else if (heard === "ten") {
            Still.tenStill();
        } else if (heard !== "unlock") {
            Still.say();
        }
        if (locks) {
            Still.locked = false;
        }
    }

    function say(): void {
        console.info(`still check: the hour is ${root.gone ? "gone" : "not gone"}`);
    }

    // The file is asked for again and waited on: a view that has read
    // once answers what it read then until its next read lands, so the
    // word here was of the line before (2026-12-13).
    function wrote(): void {
        line.reload();
        line.waitForJob();
        const owed = Still.all.owed ? "yes" : "no";
        console.info(`still check: the line written at ${root.written}, a look owed ${owed}, `
            + `reads ${line.text().trim()}`);
    }

    FileView {
        id: line
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/quickshell-still`
        printErrors: false
        // Read whole as it is asked for, so the word above is of the file
        // as it stood at the write.
        blockLoading: true
    }

    IdleMonitor {
        timeout: 2
        onIsIdleChanged: {
            if (isIdle) {
                console.info("still check: two seconds with no key");
                const heard = Quickshell.env("STILL_CHECK_SLEPT");
                if (["tick", "lock", "key", "ten", "used", "unlock", "pressed"].includes(heard)) {
                    root.slept(heard);
                }
            }
        }
    }
}
