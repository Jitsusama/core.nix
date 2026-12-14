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

        // What a shell keeps beside the word, and what each thing heard makes of it.
        const kept = (state, more) => Object.assign(Stillness.begun(state, false), more ?? {});
        const quiet = all => ({ all, said: "" });
        const again = "so Joel is at the machine again";
        const before = "the shell before said his keys still";
        const lock = noon + 20 * minute;
        Expect.same("a shell starts with no lock asked for, and owes a look only where told so",
            [Stillness.begun(still, true), Stillness.begun(unseen, false),
                Stillness.begun(still, "yes")],
            [{ state: still, owed: true, asked: 0, pressed: false },
                { state: unseen, owed: false, asked: 0, pressed: false },
                { state: still, owed: false, asked: 0, pressed: false }]);
        Expect.same("a key with no lock ends a stillness and a look owed, and is said",
            [Stillness.keyed(kept(still), noon + 90 * minute),
                Stillness.keyed(kept(still, { owed: true }), noon + 90 * minute),
                Stillness.keyed(kept(back), noon + 95 * minute),
                Stillness.keyed(kept(unseen), noon)],
            [{ all: kept(back), said: `a key, ${again}` },
                { all: kept(back), said: `a key, ${again}` },
                quiet(kept(back)), quiet(kept(unseen))]);
        // A council, 2026-12-11: a key at the lock ended his stillness on the line, and
        // ten minutes on it read still from that key.
        Expect.same("a key at a locked screen moves no word and no time, and is said once a lock",
            [Stillness.keyed(kept(still, { asked: lock }), noon + 90 * minute),
                Stillness.keyed(kept(still, { asked: lock, pressed: true }), noon + 91 * minute),
                Stillness.keyed(kept(still, { owed: true, asked: lock }), noon + 90 * minute),
                Stillness.keyed(kept(back, { asked: lock }), noon + 95 * minute)],
            [{ all: kept(still, { asked: lock, pressed: true }),
                said: "a key at the locked screen, which ends no stillness" },
                quiet(kept(still, { asked: lock, pressed: true })),
                { all: kept(still, { owed: true, asked: lock, pressed: true }),
                    said: "a key at the locked screen, which ends no stillness" },
                { all: kept(back, { asked: lock, pressed: true }),
                    said: "a key at the locked screen, which ends no stillness" }]);
        Expect.same("a lock asked for is kept by when, with no key at it said yet",
            [Stillness.locking(kept(still, { pressed: true }), lock),
                Stillness.locking(kept(back, { asked: noon, pressed: true }), lock)],
            [quiet(kept(still, { asked: lock })), quiet(kept(back, { asked: lock }))]);
        Expect.same("a lock let go with keys in use says him here, and with none says nothing",
            [Stillness.lettingGo(kept(still, { asked: lock, pressed: true }), true,
                noon + 90 * minute),
                Stillness.lettingGo(kept(still, { owed: true, asked: lock }), true,
                    noon + 90 * minute),
                Stillness.lettingGo(kept(still, { asked: lock, pressed: true }), false,
                    noon + 90 * minute),
                Stillness.lettingGo(kept(back, { asked: lock }), true, noon + 95 * minute)],
            [{ all: kept(back), said: `the lock let go with keys in use, ${again}` },
                { all: kept(back), said: `the lock let go with keys in use, ${again}` },
                quiet(kept(still)), quiet(kept(back))]);
        Expect.same("ten minutes under a lock are a stillness from its asking, once",
            [Stillness.lockedLong(kept(back, { asked: lock, pressed: true })),
                Stillness.lockedLong(kept(unseen, { asked: lock })),
                Stillness.lockedLong(kept(still, { asked: lock })),
                Stillness.lockedLong(kept(back))],
            [{ all: kept({ word: "still", since: lock, stillFrom: 0 },
                { asked: lock, pressed: true }),
                said: "ten minutes under the lock, so his keys are still from when it was"
                    + " asked for" },
                { all: kept({ word: "still", since: lock, stillFrom: 0 }, { asked: lock }),
                    said: "ten minutes under the lock, so his keys are still from when it was"
                        + " asked for" },
                quiet(kept(still, { asked: lock })), quiet(kept(back))]);
        Expect.same("ten still minutes are said on what's kept, with nothing for the journal",
            [Stillness.stilledTen(kept(unseen, { asked: lock }), noon + 10 * minute),
                Stillness.stilledTen(kept(still, { owed: true }), noon + 45 * minute)],
            [quiet(kept(still, { asked: lock })), quiet(kept(still, { owed: true }))]);
        // A machine asleep says nothing and hears no key, so a lid closed inside ten
        // minutes of his last key left him read as here from before it, and a mark that
        // he's away, said as he left, stood through the whole of the next day's keys.
        // The line is said each minute: ten or more since its last saying is a sleep.
        const unsaid = "the line went unsaid ten minutes or more, as a machine asleep leaves it,"
            + " so his keys are still from when";
        const asleep = noon + 100 * minute;
        const shut = noon + 98 * minute;
        Expect.same("ten minutes or more with the line unsaid are a stillness from its last "
            + "saying, or from the lock's asking where one stands",
            [Stillness.slept(kept(back), asleep, asleep + 10 * minute),
                Stillness.slept(kept(back, { asked: shut, pressed: true }), asleep,
                    asleep + 500 * minute),
                Stillness.slept(kept(unseen), noon, noon + 45 * minute)],
            [{ all: kept({ word: "still", since: asleep, stillFrom: 0 }),
                said: `${unsaid} it was last said` },
                { all: kept({ word: "still", since: shut, stillFrom: 0 },
                    { asked: shut, pressed: true }),
                    said: `${unsaid} the lock was asked for` },
                { all: kept({ word: "still", since: noon, stillFrom: 0 }),
                    said: `${unsaid} it was last said` }]);
        Expect.same("a line said inside ten minutes, one never said, a clock gone back and "
            + "a stillness already said are no sleep",
            [Stillness.slept(kept(back), asleep, asleep + 10 * minute - 1),
                Stillness.slept(kept(back), 0, asleep + 10 * minute),
                Stillness.slept(kept(back), asleep, asleep - 10 * minute),
                Stillness.slept(kept(still, { owed: true }), asleep, asleep + 500 * minute)],
            [quiet(kept(back)), quiet(kept(back)), quiet(kept(back)),
                quiet(kept(still, { owed: true }))]);
        const wake = asleep + 500 * minute;
        const woken = { word: "here", since: wake, stillFrom: asleep };
        // Each thing heard is weighed after the sleep, never before: his first key on
        // waking, weighed first, found him here from before the lid closed and changed
        // nothing, and ten still minutes weighed first began the stillness ten minutes
        // before the waking. The order was held for the minute's saying and the lock
        // alone, in the shell, where no case reached it (a council, 2026-12-13).
        const slept = { all: kept({ word: "still", since: asleep, stillFrom: 0 }),
            said: `${unsaid} it was last said` };
        const heard = (all, what) => Stillness.heard(all, asleep, wake, what);
        Expect.same("a key, ten still minutes and ten minutes under a lock heard after a "
            + "sleep are each weighed over the stillness the sleep was",
            [heard(kept(back), Stillness.keyed),
                heard(kept(back), Stillness.stilledTen),
                heard(kept(back, { asked: shut }), Stillness.keyed),
                heard(kept(back, { asked: shut }), all => Stillness.lockedLong(all))],
            [[slept, { all: kept(woken), said: `a key, ${again}` }],
                [slept, quiet(slept.all)],
                [{ all: kept({ word: "still", since: shut, stillFrom: 0 }, { asked: shut }),
                    said: `${unsaid} the lock was asked for` },
                    { all: kept({ word: "still", since: shut, stillFrom: 0 },
                        { asked: shut, pressed: true }),
                        said: "a key at the locked screen, which ends no stillness" }],
                [{ all: kept({ word: "still", since: shut, stillFrom: 0 }, { asked: shut }),
                    said: `${unsaid} the lock was asked for` },
                    quiet(kept({ word: "still", since: shut, stillFrom: 0 }, { asked: shut }))]]);
        // A look is owed only while the word is still, where a line gone unsaid gives
        // nothing, so a look after a sleep is weighed over the stillness that stood
        // through it. The case here before owed none, and the look gave back what it was
        // given whatever the order (a council, 2026-12-14).
        Expect.same("a look owed, heard after a line went unsaid, is weighed over the "
            + "stillness that stood through it",
            heard(kept(still, { owed: true }), (all, now) => Stillness.marked(all, true, now)),
            [quiet(kept(still, { owed: true })),
                { all: kept({ word: "here", since: wake, stillFrom: still.since }),
                    said: `${before}, but someone is marked at the machine, so he's here` }]);
        // Whether his keys are in use is known only from before a gap, where a lid closed
        // on his last touch leaves them read as in use: a program letting the lock go as
        // the machine woke said him here with nobody there (a council, 2026-12-14).
        Expect.same("a line is gone unsaid from ten minutes on, and never one that was never "
            + "said or one a clock gone back is ahead of",
            [Stillness.gapped(asleep, asleep + 10 * minute - 1),
                Stillness.gapped(asleep, asleep + 10 * minute), Stillness.gapped(0, wake),
                Stillness.gapped(asleep, asleep - 10 * minute)],
            [false, true, false, false]);
        const under = kept(back, { asked: shut });
        const free = quiet(kept({ word: "still", since: shut, stillFrom: 0 }));
        Expect.same("the lock let go as the first thing heard after a line went unsaid says "
            + "nobody here, keys in use before it or not, over a stillness the sleep was "
            + "and over one that stood already; inside ten minutes it says him here where "
            + "they are in use and nothing where they aren't",
            [heard(under, Stillness.letGo(true))[1], heard(under, Stillness.letGo(false))[1],
                heard(kept(still, { asked: shut, pressed: true }), Stillness.letGo(true))[1],
                Stillness.heard(kept(still, { asked: shut }), asleep, asleep + minute,
                    Stillness.letGo(true))[1],
                Stillness.heard(under, asleep, asleep + minute, Stillness.letGo(false))[1]],
            [free, free, quiet(kept(still)),
                { all: kept({ word: "here", since: asleep + minute, stillFrom: still.since }),
                    said: `the lock let go with keys in use, ${again}` },
                quiet(kept(back))]);
        Expect.same("with no ten minutes gone the thing heard is weighed over what is kept",
            [Stillness.heard(kept(still), asleep, asleep + minute, Stillness.keyed),
                Stillness.heard(kept(back), 0, wake, Stillness.stilledTen)],
            [[quiet(kept(still)),
                { all: kept({ word: "here", since: asleep + minute, stillFrom: still.since }),
                    said: `a key, ${again}` }],
                [quiet(kept(back)),
                    quiet(kept({ word: "still", since: wake - 10 * minute, stillFrom: 0 }))]]);
        // The first shell of a session found no line and said him here since no time at
        // all, which nothing that asks since when he's been back could read: a mark said
        // before the machine was shut down stood until his next ten still minutes.
        Expect.same("a shell starts from the word the one before kept, owing a look where "
            + "that was still, and with none kept says him here from its start",
            [Stillness.started(still, noon + 5 * minute),
                Stillness.started(back, noon + 95 * minute), Stillness.started(null, noon)],
            [quiet(kept(still, { owed: true })), quiet(kept(back)),
                { all: kept({ word: "here", since: noon, stillFrom: 0 }),
                    said: "no line was kept by a shell before, so Joel is here from this start" }]);
        Expect.same("who's marked at the machine ends a look owed, and only that",
            [Stillness.marked(kept(still, { owed: true }), false, noon + 120 * minute),
                Stillness.marked(kept(still, { owed: true }), true, noon + 90 * minute),
                Stillness.marked(kept(still, { owed: true, asked: lock }), true,
                    noon + 90 * minute),
                Stillness.marked(kept(still, { owed: true, asked: lock }), false,
                    noon + 90 * minute),
                Stillness.marked(kept(still), true, noon + 90 * minute)],
            [{ all: kept(still),
                said: `${before} and nobody is marked at the machine, so they're still from`
                    + " when it said" },
                { all: kept(back),
                    said: `${before}, but someone is marked at the machine, so he's here` },
                { all: kept(still, { asked: lock }),
                    said: `${before}, and whoever is marked at the machine is at a locked`
                        + " screen, so they're still from when it said" },
                { all: kept(still, { asked: lock }),
                    said: `${before} and nobody is marked at the machine, so they're still from`
                        + " when it said" },
                quiet(kept(still))]);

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
