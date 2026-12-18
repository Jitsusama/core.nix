// Where the letter in the puppy's jaws is drawn with its bag on (Joel,
// 2026-12-17: "Even his bag changes sizes when it is on or off him"), as
// MarginCatHolds.js says it, in Qt's own engine, with the theme's own
// drawings: how far out of its jaws' place each drawing takes it, that
// it stands clear of the bag's cloth in every drawing that has the bag
// in it and nowhere else, and that it never jumps. margin-cat-letters.qml
// holds its round.
import QtQuick
import "Cases.js" as Cases
import "Ledge.js" as Ledge
import "MarginCatDrawings.js" as Drawings
import "MarginCatHolds.js" as Holds
import "MarginCatLetters.js" as Letters
import "MarginCatMail.js" as Mail
import "MarginCatPosts.js" as Posts
import "MarginCatWaits.js" as Waits

QtObject {
    // How far out, what's seen of it and how it goes, in turn: Cases.js
    // keeps each that fails or throws, so qml ends failed on one.
    Component.onCompleted: {
        const failures = Cases.failed(expect => {
            clears(expect);
            shows(expect);
            flows(expect);
        });
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // Stood with its bag on and a letter in its jaws, 100 out, the way
    // it `faces`, in a `pose`.
    function bears(faces: int, pose: string): var {
        return Object.assign(Mail.bare(), {
            puppy: Mail.posed(pose, 100, "laden", faces),
            held: Mail.jaws(100, Mail.CARRIED, faces)
        });
    }

    // Every drawing it has with its bag on and a letter in its jaws:
    // its round with a turn about in it, its gallop from far off, and
    // sat to wait each way it sits, either way round.
    function borne(): var {
        const turned = { slowdown: 1, ends: 140, back: 300, closed: { ends: true, back: false } };
        const far = { slowdown: 1, ends: 700, back: 300 };
        const sat = [];
        for (const how of Object.keys(Waits.SAT.jaws)) {
            for (const faces of [-1, 1]) {
                const from = bears(faces, Mail.DRAWN.bears[0]);
                sat.push(Object.assign(from, Waits.seated({ now: from }, how, faces)));
            }
        }
        return [Posts.shows(Mail.bare(), Ledge.want(3, true), turned),
            Posts.shows(Mail.bare(), Ledge.want(1, true), far)]
            .reduce((all, showing) => all.concat(Ledge.drawn(showing).map(on => on.stands)), [])
            .filter(stands => stands.puppy && stands.held).concat(sat);
    }

    // How many columns of it show between the letter's ink, drawn at
    // `held`, and its bag's cloth, on the rows the letter lies on, as
    // the ledge `stands`: null where its drawing has no bag in it.
    function between(stands: var, held: var): var {
        const rows = Drawings.poses[stands.puppy.pose];
        const faces = stands.puppy.faces;
        // The letter's last inked column in its own square, turned the
        // way the drawing is kept, facing her.
        const ends = -faces * (held.x - stands.puppy.x) + Letters.INK.right;
        const cloth = Drawings.things.letter.map((row, at) => (/[^.]/.test(row)
            ? rows[at + held.y - (stands.puppy.lifted ?? 0)] ?? "" : ""))
            .map(row => row.search(/[%&]/)).filter(at => at >= 0);
        return cloth.length === 0 ? null : Math.min(...cloth) - 1 - ends - 1;
    }

    function clears(expect) {
        const stride = Mail.DRAWN.bears[0];
        const lying = Object.assign(bears(-1, stride), { bag: Letters.BAG });
        const kept = bears(-1, stride);
        expect("with his bag on, the letter in his jaws is drawn two pixels further out the way "
            + "he faces, its row his jaws' own",
            [Holds.drawn(bears(-1, stride)), Holds.drawn(bears(1, stride))],
            [{ x: 100 - Mail.JAWS - 2, y: Mail.CARRIED, over: true },
                { x: 100 + Mail.JAWS + 2, y: Mail.CARRIED, over: true }]);
        expect("three quarters round and sat looking up one, and square on to him where it's laid",
            [Mail.DRAWN.veers.both, Waits.SAT.both.looks, Mail.DRAWN.bearsAbout]
                .map(pose => Holds.out(bears(-1, pose))), [1, 1, 0]);
        expect("his bag lying, it's where his jaws are, as it is with no letter and no puppy",
            [Holds.drawn(lying), Holds.out(Object.assign(bears(-1, stride), { held: null })),
                Holds.drawn(Mail.bare())],
            [Mail.jaws(100, Mail.CARRIED, -1), 0, null]);
        Holds.drawn(kept);
        expect("and only what's drawn moves: where the ledge stands is as it was planned",
            kept.held, Mail.jaws(100, Mail.CARRIED, -1));
    }

    // Its end met the bag's edge in every drawing with both, so the two
    // read as one shape.
    function shows(expect) {
        const wrong = [];
        const seen = new Set();
        const round = Ledge.drawn(Ledge.plan(Mail.bare(), 3, true)).map(on => on.stands)
            .filter(stands => stands.puppy && stands.held);
        for (const stands of borne().concat(round)) {
            const pose = stands.puppy.pose;
            const worn = Drawings.poses[pose].some(row => /[%&]/.test(row));
            const gap = between(stands, Holds.drawn(stands));
            seen.add(pose.replace(/^puppy([A-Z][a-z]+).*$/, "$1"));
            const said = worn !== (stands.bag === null)
                ? `his bag ${worn ? "on" : "off"}, lying ${stands.bag}`
                : worn && pose !== Mail.DRAWN.bearsAbout && gap !== null
                    && gap < (pose === Mail.DRAWN.veers.both ? 1 : 2)
                    ? `${gap} between the letter and his bag`
                    : !worn && Holds.out(stands) !== 0
                        ? "the letter drawn out of his jaws with no bag on him" : "";
            if (said !== "" && !wrong.includes(`${pose}: ${said}`))
                wrong.push(`${pose}: ${said}`);
        }
        expect("in every drawing with his bag on, two columns of him show between the letter "
            + "and his bag, one three quarters round, and with his bag off it's in his jaws",
            wrong, []);
        expect("over his strides, his gallop, his sits and his bag coming off, and his carry "
            + "with it off",
            ["Bearing", "Rushing", "Unslinging", "Carrying"].map(kind => seen.has(kind)),
            [true, true, true, true]);
    }

    // Drawn so, it goes as he does: by him it never moves over two
    // pixels a drawing but where it's laid square on to him.
    function flows(expect) {
        const square = [Mail.DRAWN.fronts, Mail.DRAWN.bearsAbout];
        const jumps = [];
        let from = Mail.bare();
        const away = Ledge.want(0, false, { laid: false, leaves: -1 });
        for (const wanted of [Ledge.want(3, true), away, Ledge.want(2, true),
            Ledge.want(4, false)]) {
            const showing = Posts.shows(from, wanted, Ledge.pace);
            let was = from;
            for (const on of Ledge.drawn(showing)) {
                const now = on.stands;
                const turned = [was, now].some(one => square.includes(one.puppy?.pose));
                if (was.held && now.held && !turned) {
                    const by = Holds.drawn(now).x - now.puppy.x
                        - (Holds.drawn(was).x - was.puppy.x);
                    if (Math.abs(by) > 2)
                        jumps.push(`${was.puppy.pose} to ${now.puppy.pose}: ${by}`);
                }
                was = now;
            }
            from = showing.done;
        }
        expect("as his bag comes off and goes on, the letter moves by him no more than two "
            + "pixels a drawing", jumps, []);
    }
}
