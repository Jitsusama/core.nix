// What the shell says of Joel's keys, still or in use, run in Qt's own
// JavaScript engine, the one the shell runs it in. The
// `the-shell-says-how-long-his-keys-were-still` check copies
// modules/quickshell/Stillness.js and tests/lib/Expect.js beside this file
// and runs it offscreen.
import QtQuick
import "Expect.js" as Expect
import "Stillness.js" as Stillness

QtObject {
    // A case that doesn't hold throws, and ends the test as a failure.
    Component.onCompleted: Expect.run(cases)

    function cases() {
        const minute = 60000;
        const noon = 1796990400000;
        const unseen = Stillness.unseen();
        const still = { word: "still", since: noon, stillFrom: 0 };
        const back = { word: "here", since: noon + 90 * minute, stillFrom: noon };

        // Joel, 2026-12-11: "any time i do not interface with the computer for an hour,
        // but then, we need to have logic to auto-discover when i am back".
        Expect.same("ten minutes with no key is a stillness from his last key",
            [Stillness.went(unseen, noon + 10 * minute),
                Stillness.went(back, noon + 200 * minute)],
            [still, { word: "still", since: noon + 190 * minute, stillFrom: 0 }]);
        Expect.same("a stillness already said keeps its own beginning",
            Stillness.went(still, noon + 45 * minute), still);
        Expect.same("a key after a stillness says him here from then, and what it ended",
            Stillness.came(still, noon + 90 * minute), back);
        Expect.same("a key with no stillness said changes nothing",
            [Stillness.came(unseen, noon), Stillness.came(back, noon + 91 * minute)],
            [unseen, back]);
        Expect.same("his keys are gone an hour from his last, and never while he's here",
            [Stillness.hourGone(still, noon + 60 * minute - 1),
                Stillness.hourGone(still, noon + 60 * minute),
                Stillness.hourGone(still, noon + 600 * minute),
                Stillness.hourGone(back, noon + 600 * minute),
                Stillness.hourGone(unseen, noon + 600 * minute)],
            [false, true, true, false, false]);

        // The file's line, for the shell after this one and for what asks outside it.
        Expect.same("each word is said with its times, when, and the lock's word, and nothing else",
            [Stillness.line(still, noon + 11 * minute, false),
                Stillness.line(back, noon + 91 * minute, true),
                Stillness.line(unseen, noon, false), Stillness.line(still, noon, true)],
            [`{"word":"still","since":${noon},"said":${noon + 11 * minute},"locked":false}\n`,
                `{"word":"here","since":${noon + 90 * minute},"still_from":${noon},`
                + `"said":${noon + 91 * minute},"locked":true}\n`,
                `{"word":"here","since":0,"still_from":0,"said":${noon},"locked":false}\n`,
                `{"word":"still","since":${noon},"said":${noon},"locked":true}\n`]);
        Expect.same("a lock's word that is no yes is said as not locked",
            [undefined, null, 1, "true"].map(word => Stillness.line(unseen, noon, word)),
            [0, 1, 2, 3].map(() =>
                `{"word":"here","since":0,"still_from":0,"said":${noon},"locked":false}\n`));
        Expect.same("a line read back says the word it was written with",
            [still, back, unseen].map(state => Stillness.read(Stillness.line(state, noon, true))),
            [still, back, unseen]);
        Expect.same("a line that says neither word with its times is no word kept",
            ["", "still", "{", "null", "[]", "{\"word\":\"gone\",\"since\":5}",
                "{\"word\":\"still\"}", "{\"word\":\"still\",\"since\":0}",
                "{\"word\":\"still\",\"since\":-5}", "{\"word\":\"still\",\"since\":1.5}",
                "{\"word\":\"still\",\"since\":\"5\"}", "{\"word\":\"here\",\"since\":5}",
                "{\"word\":\"here\",\"since\":5,\"still_from\":\"1\"}"]
                .map(text => Stillness.read(text)),
            [null, null, null, null, null, null, null, null, null, null, null, null, null]);
    }
}
