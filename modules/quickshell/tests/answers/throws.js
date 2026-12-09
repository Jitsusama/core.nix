// The cases of a place whose cases throw, which ../answers.qml runs with
// every place's; its opening comment says how. No place of the launcher's:
// the places here stand in for one, handed to the very run the root makes.
.import "common.js" as Common

// A value that throws as it's read, as `${error}` reads it.
const unsayable = ({
    toString: () => {
        throw new Error("unsaid");
    }
});

// Four places: two that hold, one whose case throws an Error and one that throws
// what can't be said. Each of the two that hold counts three cases asked.
function standIns(ran) {
    const holds = name => ({
        run: () => {
            ran.push(name);
            return 3;
        }
    });
    return {
        before: holds("before"),
        broken: {
            run: () => {
                ran.push("broken");
                throw new TypeError("no such member");
            }
        },
        mute: {
            run: () => {
                ran.push("mute");
                throw unsayable;
            }
        },
        after: holds("after")
    };
}

function run(failures, fromRoot) {
    let cases = 0;
    const check = Common.checker(failures, () => {
        cases++;
    });
    const ran = [];
    const told = [];
    const asked = Common.inTurn(standIns(ran), told, fromRoot);
    check("the places run past two that throw", ran, ["before", "broken", "mute", "after"]);
    check("the cases counted past two places that throw", asked, 6);
    check("how many failures two throwing places leave", told.length, 2);
    // The line is this file's, wherever the check copies it, so only its end is held.
    const unasked = "threw, its cases from there on unasked:";
    const where = new RegExp(`^answers/broken\\.js ${unasked} TypeError: no such member`
        + " at \\S*answers/throws\\.js:\\d+$");
    // Said whole where it's otherwise, so the failure shows the line that was told.
    check("a place that throws says its file, its throw and the line",
        `${told[0]}`.replace(where, "as it should"), "as it should");
    check("a throw that can't be said", told[1],
        `answers/mute.js ${unasked} a throw that can't be said`);
    return cases;
}
