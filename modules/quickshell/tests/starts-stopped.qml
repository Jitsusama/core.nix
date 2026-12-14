// Starts Stopped's Let Them Start, run in Qt's own JavaScript
// engine, the one the shell runs them in. The
// `starts-stopped-lifts-only-on-joels-return` check copies
// modules/quickshell/launcher/StartsStopped.js, launcher/Sprouting.js and
// tests/lib/Expect.js beside this file and runs it offscreen.
import QtQuick
import "Expect.js" as Expect
import "launcher/StartsStopped.js" as StartsStopped

QtObject {
    // A case that doesn't hold throws, and ends the test as a failure.
    Component.onCompleted: Expect.run(cases)

    readonly property var letStart: ({ key: "verb:agents:starts:let",
        ask: { ask: "let-them-start" } })
    readonly property var stood: ({ kind: "starts-stopped",
        acts: [{ key: "verb:details", step: "drawer" }, letStart] })

    function cases() {
        // Which act lifts it.
        Expect.same("Let Them Start lifts the stop", StartsStopped.lifts(letStart), true);
        Expect.same("a look at its drawer doesn't", StartsStopped.lifts(stood.acts[0]), false);
        Expect.same("nor does Let Them Start with nothing to ask",
            StartsStopped.lifts({ key: "verb:agents:starts:let" }), false);

        // Only Joel's own Return lifts it, failing closed.
        Expect.same("his Return in the launcher lifts it",
            StartsStopped.mayLift({ cataloguing: false, walking: false }), true);
        Expect.same("a walk from outside lifts nothing",
            StartsStopped.mayLift({ cataloguing: true, walking: false }), false);
        Expect.same("nor does a walk's act run once the launcher is gone",
            StartsStopped.mayLift({ cataloguing: false, walking: true }), false);
        Expect.same("no launcher lifts nothing", StartsStopped.mayLift(null), false);
        Expect.same("a launcher that doesn't say it isn't walked lifts nothing",
            StartsStopped.mayLift({}), false);

        // The lift is held at the send too, by its ask, whatever key carried it.
        const his = { cataloguing: false, walking: false };
        const walk = { cataloguing: false, walking: true };
        Expect.same("his Return's lift is sent as asked",
            StartsStopped.sent(letStart.ask, his), letStart.ask);
        Expect.same("a walk's lift is not sent, under any act's key",
            [StartsStopped.sent(letStart.ask, walk), StartsStopped.sent(letStart.ask, null)],
            [null, null]);
        Expect.same("any other ask is sent for a walk as asked",
            StartsStopped.sent({ ask: "pause" }, walk), { ask: "pause" });
    }
}
