// How the margin cat is drawn, and petted and picked up with the mouse
// (MarginCat.js), in Qt's own
// JavaScript engine, the one the shell runs it in, with the theme's own
// drawings of it sitting, leaning and swatting. The
// `the-margin-cat-sits-above-its-column` check copies modules/margin-cat's
// scripts beside this file, with those drawings as MarginCatDrawings.js, and
// runs `qml -platform offscreen margin-cat-pets.qml`.
import QtQuick
import "MarginCat.js" as MarginCat
import "MarginCatDrawings.js" as Drawings

QtObject {
    // A test that throws ends as a failure, rather than leaving qml running.
    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            console.warn(`the test threw: ${error}`);
            Qt.exit(1);
        }
    }

    function run() {
        const failures = [];
        const expect = (name, got, want) => {
            if (JSON.stringify(got) !== JSON.stringify(want))
                failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
        };
        shaded(expect);
        sits(expect);
        drops(expect);
        shakes(expect);
        winds(expect);
        flicks(expect);
        slings(expect);
        smiles(expect);
        strokes(expect);
        rests(expect);
        leans(expect);
        swats(expect);
        held(expect);
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // Drawn finer and in shades (Joel, 2026-12-14: "higher fidelity pixel
    // art, and preferly in a few shades"): each letter of a drawing names a
    // shade, which the shell mixes from the theme's voice.
    function shaded(expect) {
        const letters = drawing => Array.from(new Set(drawing.join(""))).sort().join("");
        expect("sitting, it's drawn in eight shades and clear, a letter each",
            letters(Drawings.poses.sitting), "#'+-.=@ow");
        const all = Object.values(Drawings.poses).concat(Object.values(Drawings.pixels));
        const square = MarginCat.CELLS * MarginCat.FINE;
        expect("and each drawing of it, its yarn and the puppy in those alone, 32 pixels square",
            [square, all.filter(drawing => /[^#'+\-.=@ow%&~;:]/.test(drawing.join(""))
                || drawing.length !== square || drawing.some(row => row.length !== square))],
            [32, []]);
        // What the puppy wears isn't of him (Joel, 2026-12-16 19:24Z: "the bag on
        // his back doesn't look great"): his pack is canvas's two shades and the
        // letters in it paper's three, a sign each, and nothing else is drawn in them.
        const packed = /^(mailbag|puppy(Posting|Bearing|Bolting|Rushing|Shouldering|Unslinging))/;
        expect("but his pack and the letters in it, in canvas's two and paper's three besides",
            Object.keys(Drawings.poses).filter(name => !packed.test(name)
                && /[%&~;:]/.test(Drawings.poses[name].join(""))),
            []);
        // His bag is one drawing (Joel, 2026-12-17 23:10Z: "Even his bag changes sizes
        // when it is on or off him"): wherever its canvas shows, across his back, by
        // him or laid, it's the laid bag's own pixels, moved and never redrawn, so no
        // drawing of him can hold a smaller bag or a bigger one.
        const laid = Drawings.poses.mailbag;
        const canvas = drawing => drawing.reduce((cells, row, y) => cells.concat(Array.from(row)
            .map((cell, x) => ({ x, y, cell })).filter(at => /[%&]/.test(at.cell))), []);
        const moves = Array.from({ length: square * 17 },
            (_, at) => ({ across: at % 17 - 8, down: -Math.floor(at / 17) }));
        const itsOwn = cells => moves.some(by => cells.every(at =>
            (laid[at.y - by.down] ?? "")[at.x - by.across] === at.cell));
        const bagged = Object.keys(Drawings.poses)
            .filter(name => /[%&]/.test(Drawings.poses[name].join("")));
        expect("his bag is the laid bag's own pixels wherever he has it",
            [bagged.length > 60, bagged.filter(name => !itsOwn(canvas(Drawings.poses[name])))],
            [true, []]);
        // And it's seen as one size (the same words): it's on his near side, so he's behind
        // it and never it behind him. Where it lies, as he stands over it, squats and sits
        // against it, every pixel of it is in sight; on his back, every pixel past his head
        // and his flown ear, his tail behind it. Under him it was a sliver three
        // columns wide and a wedge past his haunch, and worn it had his tail on its face.
        // Turning about he's square on, and it's behind him where he isn't.
        const ink = laid.reduce((cells, row, y) => cells.concat(Array.from(row)
            .map((cell, x) => ({ x: x + 7, y: y - 20, cell })).filter(at => at.cell !== ".")), []);
        const top = name => Drawings.poses[name].findIndex(row => /[%&]/.test(row)) - 1;
        const lost = (name, from) => ink.filter(at => at.x >= from
            && (Drawings.poses[name][at.y + top(name)] ?? "")[at.x] !== at.cell).length;
        const side = bagged.filter(name => !/^mailbag$|(About|Veering)$/.test(name));
        expect("his bag is whole where it lies and whole past his head on his back",
            [side.length > 60, side.filter(name => lost(name, top(name) < 20 ? 25 : 0) > 0)],
            [true, []]);
        // Stood behind it he was a head on a box, no leg of his seen. A foreleg stands
        // on the ledge before the bag's near edge, his chest over its lip, and none is
        // up on it (Joel, 2026-12-14 16:52Z, of two paws up on a letter: "it looks
        // weird"), which the bag whole where it lies holds.
        const planted = name => /[#=+']/.test(Drawings.poses[name][square - 2].slice(0, 12));
        expect("where his bag lies a paw of his is on the ledge before it",
            [side.filter(name => top(name) === 20).length,
                side.filter(name => top(name) === 20 && !planted(name))], [16, []]);
    }

    // The puppy sat is one dog (Joel, 2026-12-17 23:10Z: "the puppy currently has way less
    // care and attention than the kitty in so many ways, timing, sizing, animation
    // quality"): facing or three quarters round, a letter in his jaws or none, his bag
    // by him or laid by, each sit he holds and its blink, wag and ear has its top on
    // the one row and as much of him lit as when he stands, his bag none of him. He sat
    // at 81 to 96% of his stand, his tops on three rows. Sat with his bag it stands before
    // his haunch, so there he's counted over its top, against his bare sit over that row.
    function sits(expect) {
        const held = /^puppy(Sitting|Waiting|Settling|Offering|(Posting|Bearing)Sat)/;
        const eased = /(Lidded|Shut|Wag|Cocked|Perked|Flicked)?$/;
        const sat = Object.keys(Drawings.poses)
            .filter(name => new RegExp(held.source + eased.source).test(name));
        const his = name => Drawings.poses[name].map(row => row.replace(/[%&~;:]/g, "."));
        const top = name => his(name).findIndex(row => /[^.]/.test(row));
        const lit = name => his(name).join("").replace(/\./g, "").length;
        const over = name => his(name).slice(0, 20).join("").replace(/\./g, "").length;
        const sized = name => /Sat/.test(name)
            ? over(name) / over("puppySettling") : lit(name) / lit("puppyStanding");
        expect("sat, his every sit is one height and no smaller than he stands",
            [sat.length, sat.filter(name => top(name) !== 9 || sized(name) < 0.95
                || sized(name) > 1.08)], [25, []]);
    }

    // Falling he's one dog too (the same words of Joel's): legs out and then legs down for
    // the ground, with his bag or a letter or neither, he's lit within a twelfth and his
    // top is a row apart. Legs down he was a fifth bigger, his head four rows higher.
    function drops(expect) {
        const his = name => Drawings.poses[name].map(row => row.replace(/[%&~;:]/g, "."));
        const top = name => his(name).findIndex(row => /[^.]/.test(row));
        const lit = name => his(name).join("").replace(/\./g, "").length;
        const falls = ["puppy", "puppyPosting", "puppyBearing"].map(worn => `${worn}Dropping`);
        expect("falling, he is one size legs out and legs down",
            falls.filter(fall => Math.abs(top(`${fall}A`) - top(`${fall}B`)) > 1
                || Math.abs(lit(`${fall}A`) - lit(`${fall}B`)) * 12 > lit(`${fall}A`)), []);
    }

    // Fallen with the letters he shakes it off sat as he landed, as she does on her feet (the
    // same words of Joel's): in each view of his sit his crown is a column toward his shoulder
    // and then a column away, his eyes shut with no glint in them, and from his haunches down
    // he's his sit's own pixels. Landed, he sat up as if he hadn't fallen.
    function shakes(expect) {
        const his = name => Drawings.poses[name];
        const crown = name => his(name)[9].search(/[^.]/);
        const planted = (name, sat) => his(name).slice(26).join() === his(sat).slice(26).join();
        const shaken = sat => ["A", "B"].map(turn => `${sat}Shaking${turn}`).map(name =>
            [crown(name) - crown(sat), planted(name, sat), /w/.test(his(name).join())]);
        expect("shaking a fall off, his head tosses a column each way and his feet stay",
            ["puppySettling", "puppyWaiting"].map(shaken),
            [[[1, true, false], [-1, true, false]], [[1, true, false], [-1, true, false]]]);
    }

    // Trotting, his ear swings on its own beat (the same words of Joel's): two steps of
    // his trot's eight changed nothing above his legs, bare or with a letter in his jaws.
    // His ear is flung out behind as his head comes down and swung forward as it comes up,
    // so each drawing differs above his legs from the one before it.
    function flicks(expect) {
        const above = (name, wide) =>
            Drawings.poses[name].slice(0, 24).map(row => row.slice(0, wide)).join();
        const still = (gait, strides, wide) => strides.filter((on, at) => above(gait + on, wide)
            === above(gait + strides[(at + 1) % strides.length], wide));
        expect("at a trot with no bag, no drawing holds his head still",
            ["puppyTrotting", "puppyCarrying"].map(trot =>
                still(trot, ["A", "AOn", "B", "BOn", "C", "COn", "D", "DOn"], 24)), [[], []]);
        // His gallop was his trot's first drawing over four pairs of legs: two of its four
        // steps changed nothing above them, where a check holds hers to moving all of her.
        // His head, his ear, his tail and the bag on his back each go on a beat of their
        // own now, the bag with his back and never with his head.
        const tops = gait => ["A", "B", "C", "D"].map(on => Drawings.poses[gait + on])
            .map(rows => [rows.findIndex(row => /[^.]/.test(row.slice(0, 12))),
                rows.findIndex(row => /[%&]/.test(row))]);
        expect("at a gallop every drawing moves all of him, his head one way and his bag another",
            ["puppyBolting", "puppyRushing"].map(gait =>
                [still(gait, ["A", "B", "C", "D"], 32), tops(gait)]),
            [[[], [[10, 11], [11, 12], [12, 11], [11, 10]]],
                [[], [[7, 11], [8, 12], [9, 11], [8, 10]]]]);
        // Between his trot and his gallop he canters (Joel, 2026-12-16 19:24Z: "not racing
        // across the screen"): his gallop's gathered, launched and landed drawings round one
        // of its own, where he's upright. His leg is six rows, too short to hold a foot down
        // through a drawing at that pace, so it's his gallop with less reach.
        const his = name => Drawings.poses[name];
        const reach = name => Math.max(...his(name).slice(26)
            .map(row => row.replace(/\.+$/, "").length - row.search(/[^.]/)));
        const backed = name => his(name).findIndex(row => /[%&]/.test(row));
        expect("at a canter he runs upright, his paws five columns nearer than flat out",
            ["puppyBolting", "puppyRushing"].map(gait =>
                [still(gait, ["D", "A", "Upright", "C"], 32),
                    reach(gait + "B") - reach(gait + "Upright"),
                    backed(gait + "B") - backed(gait + "Upright")]),
            [[[], 5, 1], [[], 5, 1]]);
    }

    // His bag goes on and comes off by way of his sit (the same words of Joel's; it was
    // hidden behind him and then on his back in one drawing): sat with it on, it lies where
    // it's laid, so he sits down against it and gets up wearing it, a letter held or none.
    // Each drawing of the way up with how far its bag is off the ledge: the laid bag's own
    // pixels there, some of them in sight.
    function slings(expect) {
        const laid = Drawings.poses.mailbag;
        const lies = (name, up) => Drawings.poses[name].every((row, y) => Array.from(row)
            .every((cell, x) => !/[%&]/.test(cell) || (laid[y + up] ?? "")[x - 7] === cell));
        const shown = name => Drawings.poses[name].join("").replace(/[^%&]/g, "").length;
        const way = (stood, bare, laden) => [stood, bare + "Squatting", bare + "Settling",
            laden + "Sat", laden + "SittingDown", laden + "Squatting"]
            .map((name, at) => [name, [0, 0, 0, 0, 5, 9][at]]);
        const ways = way("puppyShoulderingA", "puppyShouldering", "puppyPosting")
            .concat(way("puppyUnslingingB", "puppyUnslinging", "puppyBearing"));
        expect("by way of his sit his bag stays in sight, five rows at most",
            ways.filter(([name, up]) => !lies(name, up) || shown(name) < 12).map(([name]) => name),
            []);
    }

    // Winding up before his first stride with his pack on (the same words of Joel's; the
    // jump's squat held there read as a nod): his eyes are on his stand's row, his back and
    // the bag on it two rows down, and his feet two columns forward, so laid two pixels
    // back he draws back over feet that stay where he stood.
    function winds(expect) {
        const his = name => Drawings.poses[name];
        const reads = [name => his(name).findIndex(row => /w/.test(row)),
            name => his(name).findIndex(row => /%/.test(row)),
            name => his(name)[31].search(/[^.]/)];
        expect("winding up to go, his head stays, his back sinks two rows and his feet are planted",
            ["Posting", "Bearing"].map(worn => reads.map(read =>
                read(`puppy${worn}Gathering`) - read(`puppy${worn}Wag`))),
            [[0, 2, -2], [0, 2, -2]]);
    }

    // Her face, wherever she faces him with her mouth shut (Joel,
    // 2026-12-14, of the finer cat on his laptop: "the cat looks like it is
    // frowning"). Her mouth was two lines falling from her nose and her
    // brow's stripes met between her eyes, a frown under a scowl; it's a w
    // under her nose now, its corners a row higher than its bowls, and the
    // stripes stand side by side, high between her ears, the brow over her
    // eyes plain. Licking and yawning her mouth is open, a drawing's own.
    function smiles(expect) {
        const facing = ["batting", "battingLeft", "battingMid", "battingRight", "blinking",
            "earFlick", "grooming", "hindRaised", "leaning", "leaningLeft", "lookingAbout",
            "lookingOver", "pawRaised", "reading", "scratchingA", "scratchingB", "scruffed", "sitting",
            "tailSwish", "washing", "washingUp"];
        const where = (letters, letter) => Array.from(letters).map((at, x) => at === letter ? x : -1)
            .filter(x => x >= 0);
        const dark = (rows, y, from) => where(rows[y].slice(from, from + 6), "@");
        const stripes = (rows, y, from) => where(rows[y].slice(from, from + 9), "=");
        const frowns = facing.filter(name => {
            const rows = Drawings.poses[name];
            const y = rows.findIndex(row => row.includes("@#@@#@"));
            if (y < 0)
                return true;
            const x = rows[y].indexOf("@#@@#@");
            const up = String(dark(rows, y, x)) === "0,2,3,5"
                && String(dark(rows, y + 1, x)) === "1,4";
            const brow = Math.min(...where(rows[y - 8], "@").filter(at => at >= x - 2));
            const apart = stripes(rows, y - 7, brow).length === 4
                && String(stripes(rows, y - 7, brow)) === String(stripes(rows, y - 6, brow))
                && /^#+$/.test(rows[y - 5].slice(x, x + 6));
            return !up || !apart;
        });
        expect("her mouth turns up at its corners, her brow's stripes apart, wherever she faces him",
            frowns, []);
    }

    // Petted with the mouse (VKCF3Z, b8fc852e): a pointer that moved onto
    // it as it sits, never one it walked or sat down under, nor one passing
    // over, which leaves before the pet's 300 ms.
    function strokes(expect) {
        const hand = { x: 405, y: 7 };
        expect("a pointer moved onto it as it sits strokes it",
            [MarginCat.strokes(null, hand, 5000), MarginCat.strokes({ x: 404, y: 7 }, hand, 5000)],
            [true, true]);
        expect("never one it came to under, still where it was",
            [MarginCat.strokes(null, hand, -1), MarginCat.strokes(null, hand, 50),
                MarginCat.strokes({ x: 405, y: 7 }, hand, 5000)],
            [false, false, false]);
        expect("resting on it 300 ms, and leaning 600 ms after it goes",
            [MarginCat.PETS, MarginCat.PETTED], [300, 600]);
    }

    // When its rest begins, which a pet waits on: on niri's answer for the
    // first frame synced after it sat, never one a walk began, and never
    // by asking for frame after frame (2026-11-24, #6382's rounds).
    function rests(expect) {
        // It sat at 1000 ms with 40 frames begun. A frame's times are its
        // sync's, above the 0 timesOf gives one rendered without a sync,
        // except in the case that holds that 0 and the three fed {}, a
        // frame whose times were overwritten or never kept.
        const rest = (frame, synchronizing, asked) =>
            MarginCat.restFrom(frame, { synchronizing, asked }, 40, 1000);
        expect("a frame synced as it sat or after begins it, ask or none",
            [rest(41, 1000, true), rest(42, 1016.5, false)], ["begins", "begins"]);
        expect("one that took the ask but synced before it sat asks again, the 40th too",
            [rest(41, 999.9, true), rest(40, 998, true)], ["asks", "asks"]);
        expect("a walk's frame synced before it sat is only heard, the 40th too",
            [rest(40, 990, false), rest(39, 980, false)], ["waits", "waits"]);
        expect("one begun before the 40th that took an earlier sitting's ask is only heard",
            [rest(39, 990, true), rest(38, 970, true)], ["waits", "waits"]);
        expect("a frame rendered without a sync never begins it, as one synced before it sat",
            [rest(41, 0, true), rest(41, 0, false)], ["asks", "waits"]);
        expect("a walk's frame begun before the 40th, its times overwritten, is only heard",
            MarginCat.restFrom(39, {}, 40, 1000), "waits");
        expect("from the 40th on, one nothing was kept of begins it rather than asking on",
            [MarginCat.restFrom(40, {}, 40, 1000), MarginCat.restFrom(41, {}, 40, 1000)],
            ["begins", "begins"]);
    }

    // Its lean toward the hand (VKCF3Z, 10bacc58): only its head moves, so
    // it never hops away from the hand.
    function leans(expect) {
        expect("it leans toward the pointer's side",
            [MarginCat.leansTo(3, 16), MarginCat.leansTo(12, 16)], [-1, 1]);
        // Each a drawing of its own, on sitting's square, so nothing of it
        // is drawn from anywhere but where it sits.
        const sitting = Drawings.poses.sitting;
        const toLeft = MarginCat.leaning(-1, Drawings.poses);
        const toRight = MarginCat.leaning(1, Drawings.poses);
        const moved = (row, way) => way > 0 ? `.${row.slice(0, -1)}` : `${row.slice(1)}.`;
        expect("leaning either way, its body and tail are on sitting's pixels",
            [toLeft.slice(body), toRight.slice(body)], [sitting.slice(body), sitting.slice(body)]);
        // Its head from its ears down to its brow: the rows over its eyes.
        const brow = sitting.slice(0, eyes - 1);
        expect("and only its head a pixel down and toward the hand, eyes shut",
            [toLeft.slice(1, eyes), toRight.slice(1, eyes),
                /wo/.test(toLeft.concat(toRight).join(""))],
            [brow.map(row => moved(row, -1)), brow.map(row => moved(row, 1)), false]);
    }

    // The rows of sitting's drawing its open eyes begin on, its tail's tip
    // begins on, its head ends above, and its body is all there is from:
    // what a lean and a swat leave where they are.
    readonly property int eyes: 13
    readonly property int tail: 17
    readonly property int neck: 20
    readonly property int body: 22

    // A swat (VKCF3Z, 73c59942): a pointer crossing it on its way elsewhere,
    // gone before a pet would lean it in, has it swat after it now and then,
    // never so often it nags, and never as it dozes.
    function swats(expect) {
        const rolls = Array.from({ length: 100 }, (_, i) => i / 100);
        expect("a pointer crossing it swats about one time in three",
            rolls.filter(roll => MarginCat.swats(true, 30000, false, roll)).length, 34);
        expect("never one that stopped on it, never twice within 20 s, never asleep",
            [MarginCat.swats(false, 30000, false, 0), MarginCat.swats(true, 19999, false, 0),
                MarginCat.swats(true, 20000, false, 0), MarginCat.swats(true, 30000, true, 0)],
            [false, false, true, false]);
        // On the screen a swat ran 83 ms past its hold, from the paw's
        // first frame to the sit, at 60 Hz and at 120 (VKCF3Z, 38d40d08: 283
        // ms with a 200 ms hold), and the paw must be back within 250.
        expect("its paw is back down within 250 ms of showing", MarginCat.SWATS + 83 <= 250,
            true);
        // Each a drawing of its own, on sitting's square.
        const sitting = Drawings.poses.sitting;
        const toLeft = MarginCat.swatting(-1, Drawings.poses);
        const toRight = MarginCat.swatting(1, Drawings.poses);
        // Its paw is every pixel drawn otherwise than sitting draws it, and
        // so the rest of it is on sitting's pixels: by row and column.
        const paw = drawing => drawing.reduce((lit, row, r) => lit.concat(row.split("")
            .map((letter, c) => sitting[r][c] === letter ? null : { r, c })
            .filter(at => at !== null)), []);
        // The paw is her own leg, lifted (Joel, 2026-12-15: "the batting does
        // not look like her paw is attached to her"): that fore foot is off
        // the ground line, where sitting's two stand from columns 10 and 14,
        // and from the paw's top down to her shoulder no row is left as
        // sitting drew it, so nothing hangs beside her.
        const stands = (drawing, from) => /['+]/.test(drawing[30].slice(from, from + 2));
        const limb = drawing => paw(drawing).filter(at => at.r < 27).map(at => at.r);
        const joined = drawing => Math.max(...limb(drawing)) - Math.min(...limb(drawing)) + 1
            === new Set(limb(drawing)).size && Math.max(...limb(drawing)) >= neck;
        expect("toward its tail its right fore paw is up by that cheek, off the ground, joined to it",
            [stands(toRight, 10), stands(toRight, 14), joined(toRight),
                Math.min(...limb(toRight)) < tail],
            [true, false, true, true]);
        // Its tail is where a low reach would go on that side, so only the
        // other has one (Joel, 2026-12-14: "more action in each part").
        expect("or its left reached out low from its chest, under its head, as much its own leg",
            [stands(toLeft, 10), stands(toLeft, 14), joined(toLeft),
                Math.min(...limb(toLeft)) >= neck],
            [false, true, true, true]);
        // And so with every paw she lifts where she sits: a fore paw to bat,
        // to lick and to wash, and a hind one, which stands from column 5,
        // to scratch ("the self cleaning looks bizarre").
        const feet = name => [5, 10, 14].map(from => stands(Drawings.poses[name], from));
        const lifts = ["pawRaised", "batting", "battingMid", "grooming", "licking", "washing",
            "washingUp"];
        expect("each fore paw she lifts where she sits leaves the ground, her other feet on it",
            lifts.filter(name => String(feet(name)) !== "true,false,true"
                || !joined(Drawings.poses[name])), []);
        expect("and to scratch it's a hind leg that leaves it, both her fore paws down",
            ["hindRaised", "scratchingA", "scratchingB"].filter(name =>
                String(feet(name)) !== "false,true,true" || !joined(Drawings.poses[name])), []);
    }

    // Picked up by Joel's hand (VKCF3Z, 9ead6710; Joel, 2026-11-12: "i want
    // to be able to also use my mouse to engage with my animals."): it hangs
    // by its scruff under the pointer, wholly on the screen; and it's over
    // the windows while held and as it falls, then as the ledge it landed
    // on says, then by its seat.
    function held(expect) {
        const at = { cell: 1, wide: 8, tall: 8, across: 1000, height: 600 };
        expect("held by the scruff, it hangs under the pointer, wholly on the screen",
            [MarginCat.held({ x: 100, y: 50 }, at), MarginCat.held({ x: 1, y: 0 }, at),
                MarginCat.held({ x: 1000, y: 599 }, at)],
            [{ x: 92, y: 46.5 }, { x: 0, y: 0 }, { x: 992, y: 592 }]);
        const tiled = { floats: false };
        const floating = { floats: true };
        expect("over the windows held and falling, then by its landing, then its seat",
            [MarginCat.inFront({ holds: true, seat: tiled }),
                MarginCat.inFront({ falls: true, landed: tiled }),
                MarginCat.inFront({ rowFalls: true, seat: tiled }),
                MarginCat.inFront({ landed: tiled, seat: floating }),
                MarginCat.inFront({ landed: floating, seat: tiled }),
                MarginCat.inFront({ landed: null, seat: floating }),
                MarginCat.inFront({ seat: floating, leaving: true }),
                MarginCat.inFront({ seat: tiled, leaving: true, aboard: true })],
            [true, true, true, false, true, true, false, true]);
        expect("its scruffed drawing hangs whole, as wide as it sits",
            [Drawings.poses.scruffed?.length, Drawings.poses.scruffed?.every(row =>
                row.length === Drawings.poses.sitting.length)],
            [MarginCat.CELLS * MarginCat.FINE, true]);
        // The GPU rig, 2026-11-16: let go, its first frame before its first
        // step drew it sitting in the air, between the scruff and the fall.
        expect("scruffed while held, falling from the frame it's let go, then as its walk",
            [MarginCat.fromHand(true, false, null), MarginCat.fromHand(false, true, null),
                MarginCat.fromHand(false, true, { beat: "falls" }),
                MarginCat.fromHand(false, false, null)],
            ["scruffed", "falling", null, null]);
        // Her puppy come to her with the mail, or looking up at her from its
        // seat, she glances its way where she sits, her eyes a pixel toward
        // it, so the two are in one scene (Joel, 2026-12-16: "the puppy needs
        // more attention on the quality of its animations and natural flow of
        // what it does").
        const eyes = name => Drawings.poses[name].findIndex(row => row.includes("woo"));
        const eyed = name => Drawings.poses[name][eyes(name)].indexOf("woo")
            - Drawings.poses.sitting[eyes("sitting")].indexOf("woo");
        expect("hailed by her puppy she glances its way where she sits, and only sat at rest",
            [MarginCat.glances(true, 1, true), MarginCat.glances(true, -1, true),
                MarginCat.glances(false, 1, true), MarginCat.glances(true, 1, false),
                MarginCat.glances(true, 0, true), eyed("lookingOver"), eyed("lookingAbout")],
            ["lookingOver", "lookingAbout", "", "", "", 1, -1]);
        // The GPU rig, 2026-11-16: wanting only its own tile while held, it
        // knew no column under Joel's hand and fell past a lower top.
        expect("every tile is wanted while it's held, as while it travels, and only then",
            [MarginCat.travels({ holding: true }), MarginCat.travels({ going: true }),
                MarginCat.travels({ going: true, handsBack: true }),
                MarginCat.travels({ moving: true }), MarginCat.travels({ resting: true }),
                MarginCat.travels({ ranging: true }), MarginCat.travels({ scouting: true }),
                MarginCat.travels({})],
            [true, true, false, true, true, true, true, false]);
    }
}
