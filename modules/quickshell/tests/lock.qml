// The shell's lock alone, from the account's own file beside it, for a check
// that starts it on a real niri
// (modules/quickshell/tests/lock-is-let-go-once-up-on-niri.sh) rather than
// in a machine. The check asks it, over the shell's own wire, to do what a
// chord or a program does, and each answer is what the lock said in the same
// turn, so the check waits on no time of its own for it.
import Quickshell
import Quickshell.Io
import QtQuick

ShellRoot {
    id: root

    Lock {
        id: theLock
    }

    // The still-keys line says the lock's word, bound as shell.qml binds it.
    Binding {
        target: Still
        property: "locked"
        value: theLock.held
    }

    IpcHandler {
        target: "lock-check"

        // Whether the lock says it's asked for or up, as the bell and the
        // sessions behind it read it (shell.qml).
        function held(): bool {
            return theLock.held;
        }

        // The lock asked for and let go in one turn, before niri can have
        // answered either, and what it says of itself right after.
        function askedThenLetGo(): bool {
            theLock.lock();
            theLock.release();
            return theLock.held;
        }

        // The same, and asked for again in that turn.
        function askedLetGoThenAsked(): bool {
            theLock.lock();
            theLock.release();
            theLock.lock();
            return theLock.held;
        }

        // The lock's word put false from outside, as a reader's mistake
        // would, which must let go of nothing.
        function putFalse(): void {
            theLock.held = false;
        }
    }
}
